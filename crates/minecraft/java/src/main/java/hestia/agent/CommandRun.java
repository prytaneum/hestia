package hestia.agent;

import java.io.PrintStream;
import java.lang.reflect.InvocationTargetException;

final class CommandRun extends ConsoleRequest {
    private static final String REPLY = "hestia:ran";
    private static final String DONE = "done";
    private static final String REFUSED = "refused";
    private static final String UNKNOWN = "unknown";
    private static final String UNSUPPORTED = "unsupported";

    CommandRun(PrintStream output, String id, String text) {
        super(output, id, text);
    }

    @Override
    void answer(Object dispatcher, Object source) throws ReflectiveOperationException {
        Object parsed = Brigadier.parse(dispatcher, source, text);
        if (!isCommand(parsed) && text.startsWith(ConsoleBridge.NAMESPACE)) {
            parsed = Brigadier.parse(dispatcher, source, text.substring(ConsoleBridge.NAMESPACE.length()));
        }
        reply(REPLY, isCommand(parsed) ? execute(dispatcher, parsed) : UNKNOWN);
    }

    @Override
    void fail() {
        reply(REPLY, UNKNOWN);
    }

    @Override
    String unsupported() {
        reply(REPLY, UNSUPPORTED);
        return text + '\n';
    }

    private String execute(Object dispatcher, Object parsed) throws ReflectiveOperationException {
        try {
            dispatcher.getClass().getMethod("execute", parsed.getClass()).invoke(dispatcher, parsed);
            return DONE;
        } catch (InvocationTargetException refusal) {
            return REFUSED + ' ' + String.valueOf(refusal.getCause().getMessage()).replace('\n', ' ');
        }
    }

    private static boolean isCommand(Object parsed) throws ReflectiveOperationException {
        boolean unread = (Boolean) Brigadier.call(Brigadier.call(parsed, "getReader"), "canRead");
        Object context = Brigadier.call(Brigadier.call(parsed, "getContext"), "getLastChild");
        return !unread && Brigadier.call(context, "getCommand") != null;
    }
}
