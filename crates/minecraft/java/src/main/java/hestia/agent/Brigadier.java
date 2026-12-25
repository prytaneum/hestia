package hestia.agent;

final class Brigadier {
    private static final String PACKAGE = "com.mojang.brigadier.";

    private Brigadier() {}

    static Object call(Object target, String method) throws ReflectiveOperationException {
        return target.getClass().getMethod(method).invoke(target);
    }

    static Object child(Object node, String name) throws ReflectiveOperationException {
        return node.getClass().getMethod("getChild", String.class).invoke(node, name);
    }

    static Object parse(Object dispatcher, Object source, String text) throws ReflectiveOperationException {
        return dispatcher.getClass()
                .getMethod("parse", String.class, Object.class)
                .invoke(dispatcher, text, source);
    }

    static Class<?> type(ClassLoader loader, String name) throws ClassNotFoundException {
        return Class.forName(PACKAGE + name, false, loader);
    }
}
