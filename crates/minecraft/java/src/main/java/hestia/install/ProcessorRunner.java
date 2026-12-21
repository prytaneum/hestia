package hestia.install;

import java.io.BufferedInputStream;
import java.io.DataInputStream;
import java.io.FileInputStream;
import java.io.IOException;
import java.util.ArrayList;
import java.util.List;

public final class ProcessorRunner {
    private static final String DONE = "@hestia/processor-done";

    private ProcessorRunner() {}

    public static void main(String[] args) throws Exception {
        if (args.length != 1) {
            throw new IllegalArgumentException("expected one plan file argument");
        }
        ClassLoader parent = parentLoader();
        for (Processor processor : read(args[0])) {
            processor.run(parent);
            System.err.flush();
            System.out.println(DONE);
            System.out.flush();
        }
    }

    private static List<Processor> read(String path) throws IOException {
        try (DataInputStream input = new DataInputStream(new BufferedInputStream(new FileInputStream(path)))) {
            int count = input.readInt();
            List<Processor> processors = new ArrayList<>(count);
            for (int index = 0; index < count; index++) {
                processors.add(Processor.read(input));
            }
            return processors;
        }
    }

    private static ClassLoader parentLoader() {
        try {
            return (ClassLoader) ClassLoader.class.getMethod("getPlatformClassLoader").invoke(null);
        } catch (ReflectiveOperationException unsupported) {
            return null;
        }
    }
}
