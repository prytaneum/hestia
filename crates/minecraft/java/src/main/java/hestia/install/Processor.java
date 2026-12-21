package hestia.install;

import java.io.DataInputStream;
import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.jar.Attributes;
import java.util.jar.JarFile;
import java.util.jar.Manifest;

final class Processor {
    private final String jar;
    private final String[] classpath;
    private final String[] args;
    private final Path[] outputs;
    private final String[] hashes;

    private Processor(String jar, String[] classpath, String[] args, Path[] outputs, String[] hashes) {
        this.jar = jar;
        this.classpath = classpath;
        this.args = args;
        this.outputs = outputs;
        this.hashes = hashes;
    }

    static Processor read(DataInputStream input) throws IOException {
        String jar = readString(input);
        String[] classpath = readStrings(input);
        String[] args = readStrings(input);
        int count = input.readInt();
        Path[] outputs = new Path[count];
        String[] hashes = new String[count];
        for (int index = 0; index < count; index++) {
            outputs[index] = Paths.get(readString(input));
            hashes[index] = readString(input);
        }
        return new Processor(jar, classpath, args, outputs, hashes);
    }

    void run(ClassLoader parent) throws Exception {
        if (upToDate()) {
            System.out.println("[hestia] skipping " + jar + ": outputs are up to date");
            return;
        }
        invoke(parent);
        verify();
    }

    private boolean upToDate() throws IOException {
        if (outputs.length == 0) {
            return false;
        }
        boolean current = true;
        for (int index = 0; index < outputs.length; index++) {
            if (!Files.isRegularFile(outputs[index])) {
                current = false;
            } else if (!hashes[index].equals(sha1(outputs[index]))) {
                Files.delete(outputs[index]);
                current = false;
            }
        }
        return current;
    }

    private void verify() throws IOException {
        for (int index = 0; index < outputs.length; index++) {
            if (!Files.isRegularFile(outputs[index])) {
                throw new IllegalStateException(jar + " did not produce " + outputs[index]);
            }
            String actual = sha1(outputs[index]);
            if (!hashes[index].equals(actual)) {
                throw new IllegalStateException(
                        outputs[index] + " has sha1 " + actual + ", expected " + hashes[index]);
            }
        }
    }

    private void invoke(ClassLoader parent) throws Exception {
        URL[] urls = new URL[classpath.length + 1];
        for (int index = 0; index < classpath.length; index++) {
            urls[index] = new File(classpath[index]).toURI().toURL();
        }
        urls[classpath.length] = new File(jar).toURI().toURL();
        String mainClass = mainClass();

        Thread thread = Thread.currentThread();
        ClassLoader previous = thread.getContextClassLoader();
        try (URLClassLoader loader = new URLClassLoader(urls, parent)) {
            thread.setContextClassLoader(loader);
            Method main = Class.forName(mainClass, true, loader).getMethod("main", String[].class);
            main.invoke(null, (Object) args);
        } catch (InvocationTargetException failure) {
            Throwable cause = failure.getCause();
            if (cause instanceof Exception) {
                throw (Exception) cause;
            }
            if (cause instanceof Error) {
                throw (Error) cause;
            }
            throw failure;
        } finally {
            thread.setContextClassLoader(previous);
        }
    }

    private String mainClass() throws IOException {
        try (JarFile file = new JarFile(jar)) {
            Manifest manifest = file.getManifest();
            String mainClass = manifest == null ? null : manifest.getMainAttributes().getValue(Attributes.Name.MAIN_CLASS);
            if (mainClass == null || mainClass.trim().isEmpty()) {
                throw new IllegalStateException(jar + " declares no main class");
            }
            return mainClass.trim();
        }
    }

    private static String sha1(Path path) throws IOException {
        MessageDigest digest;
        try {
            digest = MessageDigest.getInstance("SHA-1");
        } catch (NoSuchAlgorithmException unavailable) {
            throw new IllegalStateException(unavailable);
        }
        byte[] buffer = new byte[64 * 1024];
        try (InputStream input = Files.newInputStream(path)) {
            int read;
            while ((read = input.read(buffer)) > 0) {
                digest.update(buffer, 0, read);
            }
        }
        StringBuilder hex = new StringBuilder();
        for (byte value : digest.digest()) {
            hex.append(String.format("%02x", value & 0xff));
        }
        return hex.toString();
    }

    private static String[] readStrings(DataInputStream input) throws IOException {
        String[] values = new String[input.readInt()];
        for (int index = 0; index < values.length; index++) {
            values[index] = readString(input);
        }
        return values;
    }

    private static String readString(DataInputStream input) throws IOException {
        byte[] bytes = new byte[input.readInt()];
        input.readFully(bytes);
        return new String(bytes, StandardCharsets.UTF_8);
    }
}
