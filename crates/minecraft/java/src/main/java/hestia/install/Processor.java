package hestia.install;

import java.io.DataInputStream;
import java.io.File;
import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.net.URL;
import java.net.URLClassLoader;
import java.nio.charset.StandardCharsets;
import java.util.jar.Attributes;
import java.util.jar.JarFile;
import java.util.jar.Manifest;

final class Processor {
    private final String jar;
    private final String[] classpath;
    private final String[] args;

    private Processor(String jar, String[] classpath, String[] args) {
        this.jar = jar;
        this.classpath = classpath;
        this.args = args;
    }

    static Processor read(DataInputStream input) throws IOException {
        String jar = readString(input);
        String[] classpath = readStrings(input);
        String[] args = readStrings(input);
        return new Processor(jar, classpath, args);
    }

    void run(ClassLoader parent) throws Exception {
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
