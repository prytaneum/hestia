package hestia.agent;

import java.io.PrintStream;
import java.lang.reflect.InvocationTargetException;
import java.util.Collection;
import java.util.List;
import java.util.concurrent.CompletableFuture;

final class CommandCompletion extends ConsoleRequest {
    private static final String REPLY = "hestia:suggestions";

    CommandCompletion(PrintStream output, String id, String text) {
        super(output, id, text);
    }

    @Override
    void answer(Object dispatcher, Object source) throws ReflectiveOperationException {
        try {
            suggest(dispatcher, source);
        } catch (InvocationTargetException unsupported) {
            suggestLiterals(dispatcher);
        }
    }

    @Override
    void fail() {
        suggested(0, "");
    }

    @Override
    String unsupported() {
        fail();
        return "";
    }

    private void suggestLiterals(Object dispatcher) throws ReflectiveOperationException {
        int start = Math.max(text.lastIndexOf(' ') + 1, text.startsWith("/") ? 1 : 0);
        String word = text.substring(start);
        Object node = Brigadier.call(dispatcher, "getRoot");
        for (String parent : text.substring(0, start).split("[ /]+")) {
            if (!parent.isEmpty() && node != null) {
                node = Brigadier.child(node, parent);
            }
        }
        StringBuilder values = new StringBuilder();
        if (node != null) {
            for (Object child : (Collection<?>) Brigadier.call(node, "getChildren")) {
                String name = (String) Brigadier.call(child, "getName");
                boolean literal = child.getClass().getSimpleName().equals("LiteralCommandNode");
                if (literal && name.startsWith(word) && !name.equals(ConsoleBridge.COMMAND)) {
                    values.append('\t').append(name);
                }
            }
        }
        suggested(start, values);
    }

    private void suggest(Object dispatcher, Object source) throws ReflectiveOperationException {
        int skipped = text.startsWith("/") ? 1 : 0;
        Object parsed = Brigadier.parse(dispatcher, source, text.substring(skipped));
        CompletableFuture<?> suggestions = (CompletableFuture<?>) dispatcher.getClass()
                .getMethod("getCompletionSuggestions", parsed.getClass())
                .invoke(dispatcher, parsed);
        suggestions.whenComplete((found, failure) -> {
            StringBuilder values = new StringBuilder();
            int start = 0;
            try {
                if (found != null) {
                    start = (Integer) Brigadier.call(Brigadier.call(found, "getRange"), "getStart") + skipped;
                    for (Object suggestion : (List<?>) Brigadier.call(found, "getList")) {
                        values.append('\t').append(Brigadier.call(suggestion, "getText"));
                    }
                }
            } catch (ReflectiveOperationException unreadable) {
                values.setLength(0);
            }
            suggested(start, values);
        });
    }

    private void suggested(int start, CharSequence values) {
        reply(REPLY, start + values.toString());
    }
}
