package hestia.agent;

import java.io.PrintStream;
import java.nio.charset.StandardCharsets;

abstract class ConsoleRequest {
    private static final char MARK = '\u0001';

    final String text;
    private final PrintStream output;
    private final String id;

    ConsoleRequest(PrintStream output, String id, String text) {
        this.output = output;
        this.id = id;
        this.text = text;
    }

    abstract void answer(Object dispatcher, Object source) throws ReflectiveOperationException;

    abstract void fail();

    abstract String unsupported();

    final void reply(String kind, CharSequence value) {
        byte[] line = (MARK + kind + ' ' + id + ' ' + value + '\n').getBytes(StandardCharsets.UTF_8);
        output.write(line, 0, line.length);
        output.flush();
    }
}
