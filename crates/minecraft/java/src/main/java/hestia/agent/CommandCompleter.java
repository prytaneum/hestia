package hestia.agent;

import java.io.PrintStream;
import java.lang.reflect.InvocationHandler;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Proxy;
import java.nio.charset.StandardCharsets;
import java.util.Collection;
import java.util.List;
import java.util.Queue;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ConcurrentLinkedQueue;
import java.util.function.BiConsumer;
import java.util.function.Predicate;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

final class CommandCompleter implements BiConsumer<Object, Object> {
    private static final String BRIGADIER = "com.mojang.brigadier.";
    private static final String COMMAND = "hestia:complete";
    private static final Pattern REQUEST = Pattern.compile(COMMAND + " (\\d+) (.*)\\|\n");
    private static final String REPLY = "\u0001hestia:suggestions";

    private final PrintStream output;
    private final Queue<Request> requests = new ConcurrentLinkedQueue<>();
    private volatile boolean enabled;

    CommandCompleter(PrintStream output) {
        this.output = output;
    }

    void enable() {
        enabled = true;
    }

    byte[] intercept(byte[] input) {
        Matcher line = REQUEST.matcher(new String(input, StandardCharsets.UTF_8));
        if (!line.matches()) {
            return input;
        }
        Request request = new Request(line.group(1), line.group(2));
        if (!enabled) {
            reply(request, 0, "");
            return new byte[0];
        }
        requests.add(request);
        return (COMMAND + "\n").getBytes(StandardCharsets.UTF_8);
    }

    @Override
    public void accept(Object dispatcher, Object reader) {
        if (requests.isEmpty()) {
            return;
        }
        try {
            if (COMMAND.equals(call(reader, "getString"))) {
                register(dispatcher);
            }
        } catch (ReflectiveOperationException | RuntimeException failure) {
            enabled = false;
            requests.clear();
            System.err.println("[hestia] console completion is unavailable: " + failure);
        }
    }

    private void register(Object dispatcher) throws ReflectiveOperationException {
        Object root = call(dispatcher, "getRoot");
        if (root.getClass().getMethod("getChild", String.class).invoke(root, COMMAND) != null) {
            return;
        }
        ClassLoader loader = dispatcher.getClass().getClassLoader();
        Class<?> command = type(loader, "Command");
        Class<?> builder = type(loader, "builder.ArgumentBuilder");
        Class<?> literal = type(loader, "builder.LiteralArgumentBuilder");
        InvocationHandler handler = (proxy, method, arguments) -> {
            if (method.getDeclaringClass() == Object.class) {
                return method.invoke(this, arguments);
            }
            Request request = requests.poll();
            if (request != null) {
                complete(dispatcher, call(arguments[0], "getSource"), request);
            }
            return 0;
        };
        Predicate<Object> requested = source -> !requests.isEmpty();
        Object node = literal.getMethod("literal", String.class).invoke(null, COMMAND);
        builder.getMethod("requires", Predicate.class).invoke(node, requested);
        builder.getMethod("executes", command)
                .invoke(node, Proxy.newProxyInstance(loader, new Class<?>[] {command}, handler));
        dispatcher.getClass().getMethod("register", literal).invoke(dispatcher, node);
    }

    private void complete(Object dispatcher, Object source, Request request)
            throws ReflectiveOperationException {
        try {
            suggest(dispatcher, source, request);
        } catch (InvocationTargetException unsupported) {
            suggestLiterals(dispatcher, request);
        }
    }

    private void suggestLiterals(Object dispatcher, Request request) throws ReflectiveOperationException {
        int start = Math.max(request.text.lastIndexOf(' ') + 1, request.text.startsWith("/") ? 1 : 0);
        String word = request.text.substring(start);
        Object node = call(dispatcher, "getRoot");
        for (String parent : request.text.substring(0, start).split("[ /]+")) {
            if (!parent.isEmpty() && node != null) {
                node = node.getClass().getMethod("getChild", String.class).invoke(node, parent);
            }
        }
        StringBuilder values = new StringBuilder();
        if (node != null) {
            for (Object child : (Collection<?>) call(node, "getChildren")) {
                String name = (String) call(child, "getName");
                boolean literal = child.getClass().getSimpleName().equals("LiteralCommandNode");
                if (literal && name.startsWith(word) && !name.equals(COMMAND)) {
                    values.append('\t').append(name);
                }
            }
        }
        reply(request, start, values);
    }

    private void suggest(Object dispatcher, Object source, Request request)
            throws ReflectiveOperationException {
        int skipped = request.text.startsWith("/") ? 1 : 0;
        Class<?> type = dispatcher.getClass();
        Object parsed = type.getMethod("parse", String.class, Object.class)
                .invoke(dispatcher, request.text.substring(skipped), source);
        CompletableFuture<?> suggestions = (CompletableFuture<?>)
                type.getMethod("getCompletionSuggestions", parsed.getClass()).invoke(dispatcher, parsed);
        suggestions.whenComplete((found, failure) -> {
            StringBuilder values = new StringBuilder();
            int start = 0;
            try {
                if (found != null) {
                    start = (Integer) call(call(found, "getRange"), "getStart") + skipped;
                    for (Object suggestion : (List<?>) call(found, "getList")) {
                        values.append('\t').append(call(suggestion, "getText"));
                    }
                }
            } catch (ReflectiveOperationException unreadable) {
                values.setLength(0);
            }
            reply(request, start, values);
        });
    }

    private void reply(Request request, int start, CharSequence values) {
        byte[] line = (REPLY + ' ' + request.id + ' ' + start + values + '\n')
                .getBytes(StandardCharsets.UTF_8);
        output.write(line, 0, line.length);
        output.flush();
    }

    private static Object call(Object target, String method) throws ReflectiveOperationException {
        return target.getClass().getMethod(method).invoke(target);
    }

    private static Class<?> type(ClassLoader loader, String name) throws ClassNotFoundException {
        return Class.forName(BRIGADIER + name, false, loader);
    }

    private static final class Request {
        final String id;
        final String text;

        Request(String id, String text) {
            this.id = id;
            this.text = text;
        }
    }
}
