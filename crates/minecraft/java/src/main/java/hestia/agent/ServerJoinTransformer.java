package hestia.agent;

import java.lang.instrument.ClassFileTransformer;
import java.security.ProtectionDomain;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassWriter;

final class ServerJoinTransformer implements ClassFileTransformer {
    static final String TARGET = "net/minecraft/client/Minecraft";

    private final String host;
    private final int port;

    ServerJoinTransformer(String host, int port) {
        this.host = host;
        this.port = port;
    }

    @Override
    public byte[] transform(
            ClassLoader loader,
            String className,
            Class<?> redefined,
            ProtectionDomain domain,
            byte[] bytes) {
        if (!TARGET.equals(className)) {
            return null;
        }
        try {
            ClassReader reader = new ClassReader(bytes);
            String setter = ServerSetter.find(reader);
            if (setter == null) {
                System.err.println("[hestia] ignoring quick play: no unique server setter in " + TARGET);
                return null;
            }
            ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
            reader.accept(new ServerJoinInjector(writer, setter, host, port), 0);
            return writer.toByteArray();
        } catch (Throwable failure) {
            System.err.println("[hestia] ignoring quick play: failed to transform " + TARGET);
            failure.printStackTrace();
            return null;
        }
    }
}
