package hestia.probe;

public final class JavaProbe {
    private static final String[] KEYS = {
        "java.version",
        "java.specification.version",
        "java.vendor",
        "os.arch",
        "java.home",
    };

    public static void main(String[] args) {
        for (String key : KEYS) {
            String value = System.getProperty(key);
            System.out.println(key + "=" + (value == null ? "" : value));
        }
    }
}
