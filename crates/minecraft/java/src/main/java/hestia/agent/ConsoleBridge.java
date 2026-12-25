package hestia.agent;

import java.io.PrintStream;
import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Proxy;
import java.nio.charset.StandardCharsets;
import java.util.function.BiConsumer;
import java.util.function.Predicate;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

final class ConsoleBridge implements BiConsumer<Object, String> {
    static final String COMMAND = "hestia:request";
    static final String NAMESPACE = "minecraft:";
    private static final String RUN = "run";
    private static final String COMPLETE = "complete";
    private static final Pattern REQUEST = Pattern.compile("/?(?<parent>(?:" + NAMESPACE + ")?list) " + COMMAND
            + " (?<kind>" + RUN + "|" + COMPLETE + ") (?<id>\\d+) (?<text>.*)\\|\\s*");

    private final PrintStream output;
    private volatile boolean supported;
    private volatile boolean requested;

    ConsoleBridge(PrintStream output) {
        this.output = output;
    }

    void enable() {
        supported = true;
    }

    byte[] intercept(byte[] input) {
        if (supported) {
            return input;
        }
        Matcher line = REQUEST.matcher(new String(input, StandardCharsets.UTF_8));
        return line.matches() ? request(line).unsupported().getBytes(StandardCharsets.UTF_8) : input;
    }

    @Override
    public void accept(Object dispatcher, String input) {
        if (!input.contains(COMMAND)) {
            return;
        }
        Matcher line = REQUEST.matcher(input);
        if (!line.matches()) {
            return;
        }
        try {
            register(dispatcher, line.group("parent"));
            requested = true;
        } catch (ReflectiveOperationException | RuntimeException failure) {
            System.err.println("[hestia] the console bridge is unavailable: " + failure);
            request(line).fail();
        }
    }

    private ConsoleRequest request(Matcher line) {
        String id = line.group("id");
        String text = line.group("text");
        return RUN.equals(line.group("kind"))
                ? new CommandRun(output, id, text)
                : new CommandCompletion(output, id, text);
    }

    private void answer(Object dispatcher, Object context) throws ReflectiveOperationException {
        requested = false;
        Matcher line = REQUEST.matcher((String) Brigadier.call(context, "getInput"));
        if (!line.matches()) {
            return;
        }
        ConsoleRequest request = request(line);
        try {
            request.answer(dispatcher, Brigadier.call(context, "getSource"));
        } catch (ReflectiveOperationException | RuntimeException failure) {
            System.err.println("[hestia] could not answer a request: " + failure);
            request.fail();
        }
    }

    private void register(Object dispatcher, String name) throws ReflectiveOperationException {
        Object parent = Brigadier.child(Brigadier.call(dispatcher, "getRoot"), name);
        if (parent == null) {
            throw new NoSuchMethodException(name);
        }
        Object target = Brigadier.call(parent, "getRedirect");
        if (target != null) {
            parent = target;
        }
        if (Brigadier.child(parent, COMMAND) != null) {
            return;
        }
        ClassLoader loader = dispatcher.getClass().getClassLoader();
        Class<?> command = Brigadier.type(loader, "Command");
        Class<?> builder = Brigadier.type(loader, "builder.ArgumentBuilder");
        InvocationHandler handler = (proxy, method, arguments) -> {
            if (method.getDeclaringClass() == Object.class) {
                return method.invoke(this, arguments);
            }
            answer(dispatcher, arguments[0]);
            return 0;
        };
        Object text = Brigadier.type(loader, "arguments.StringArgumentType").getMethod("greedyString").invoke(null);
        Object argument = Brigadier.type(loader, "builder.RequiredArgumentBuilder")
                .getMethod("argument", String.class, Brigadier.type(loader, "arguments.ArgumentType"))
                .invoke(null, "request", text);
        builder.getMethod("executes", command)
                .invoke(argument, Proxy.newProxyInstance(loader, new Class<?>[] {command}, handler));
        Object literal = Brigadier.type(loader, "builder.LiteralArgumentBuilder")
                .getMethod("literal", String.class)
                .invoke(null, COMMAND);
        Predicate<Object> requirement = source -> requested;
        builder.getMethod("requires", Predicate.class).invoke(literal, requirement);
        builder.getMethod("then", builder).invoke(literal, argument);
        parent.getClass()
                .getMethod("addChild", Brigadier.type(loader, "tree.CommandNode"))
                .invoke(parent, Brigadier.call(literal, "build"));
    }
}
