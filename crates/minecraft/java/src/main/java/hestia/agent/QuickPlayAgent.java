package hestia.agent;

import java.lang.instrument.Instrumentation;

public final class QuickPlayAgent {
    private static final String HOST = "hestia.quickPlay.host";
    private static final String PORT = "hestia.quickPlay.port";

    private QuickPlayAgent() {}

    public static void premain(String arguments, Instrumentation instrumentation) {
        String host = System.getProperty(HOST);
        String port = System.getProperty(PORT);
        if (host == null || port == null) {
            return;
        }
        try {
            instrumentation.addTransformer(new ServerJoinTransformer(host, Integer.parseInt(port)));
        } catch (NumberFormatException invalid) {
            System.err.println("[hestia] ignoring quick play: invalid port " + port);
        }
    }
}
