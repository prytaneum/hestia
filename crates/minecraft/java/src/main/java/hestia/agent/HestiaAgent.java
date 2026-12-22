package hestia.agent;

import java.lang.instrument.Instrumentation;

public final class HestiaAgent {
    private static final String SERVER = "server";

    private HestiaAgent() {}

    public static void premain(String arguments, Instrumentation instrumentation) {
        if (SERVER.equals(arguments)) {
            instrumentation.addTransformer(new JndiLookupDisabler());
            CommandCompleter completer = new CommandCompleter(System.out);
            System.setIn(new ConsoleInput(System.in, completer));
            DispatcherTransformer.install(instrumentation, completer);
        } else {
            QuickPlay.install(instrumentation);
        }
    }
}
