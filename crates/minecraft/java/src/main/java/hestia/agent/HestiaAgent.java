package hestia.agent;

import java.lang.instrument.Instrumentation;

public final class HestiaAgent {
    private static final String SERVER = "server";

    private HestiaAgent() {}

    public static void premain(String arguments, Instrumentation instrumentation) {
        if (SERVER.equals(arguments)) {
            instrumentation.addTransformer(new JndiLookupDisabler());
            instrumentation.addTransformer(new JlineInputTransformer());
            ConsoleBridge bridge = new ConsoleBridge(System.out);
            System.setIn(new ConsoleInput(System.in, bridge));
            DispatcherTransformer.install(instrumentation, bridge);
        } else {
            QuickPlay.install(instrumentation);
        }
    }
}
