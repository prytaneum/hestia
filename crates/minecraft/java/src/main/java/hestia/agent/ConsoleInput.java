package hestia.agent;

import java.io.BufferedInputStream;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;

final class ConsoleInput extends InputStream {
    private static final byte[] STOP = "stop\n".getBytes(StandardCharsets.US_ASCII);

    private final InputStream input;
    private final CommandCompleter completer;
    private byte[] line = new byte[0];
    private int position;
    private boolean ended;

    ConsoleInput(InputStream input, CommandCompleter completer) {
        this.input = new BufferedInputStream(input);
        this.completer = completer;
    }

    @Override
    public synchronized int read() throws IOException {
        return advance() ? line[position++] & 0xFF : -1;
    }

    @Override
    public synchronized int read(byte[] target, int offset, int length) throws IOException {
        if (length == 0) {
            return 0;
        }
        if (!advance()) {
            return -1;
        }
        int count = Math.min(length, line.length - position);
        System.arraycopy(line, position, target, offset, count);
        position += count;
        return count;
    }

    private boolean advance() throws IOException {
        while (position == line.length) {
            if (ended) {
                return false;
            }
            line = completer.intercept(nextLine());
            position = 0;
        }
        return true;
    }

    private byte[] nextLine() throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        int next;
        while ((next = input.read()) != '\n') {
            if (next < 0) {
                ended = true;
                return STOP;
            }
            bytes.write(next);
        }
        bytes.write('\n');
        return bytes.toByteArray();
    }
}
