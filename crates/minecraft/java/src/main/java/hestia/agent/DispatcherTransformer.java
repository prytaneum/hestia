package hestia.agent;

import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.security.ProtectionDomain;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

final class DispatcherTransformer implements ClassFileTransformer {
    private static final String TARGET = "com/mojang/brigadier/CommandDispatcher";
    private static final String PARSE = "parse";
    private static final String PARSE_DESCRIPTOR =
            "(Lcom/mojang/brigadier/StringReader;Ljava/lang/Object;)Lcom/mojang/brigadier/ParseResults;";
    private static final String LISTENER = "hestia.dispatcherListener";

    private final ConsoleBridge bridge;

    private DispatcherTransformer(ConsoleBridge bridge) {
        this.bridge = bridge;
    }

    static void install(Instrumentation instrumentation, ConsoleBridge bridge) {
        System.getProperties().put(LISTENER, bridge);
        instrumentation.addTransformer(new DispatcherTransformer(bridge));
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
            ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
            reader.accept(new Injector(writer), 0);
            byte[] transformed = writer.toByteArray();
            bridge.enable();
            return transformed;
        } catch (Throwable failure) {
            System.err.println("[hestia] the console bridge is unavailable: " + failure);
            return null;
        }
    }

    private static final class Injector extends ClassVisitor {
        Injector(ClassVisitor next) {
            super(Opcodes.ASM9, next);
        }

        @Override
        public MethodVisitor visitMethod(
                int access, String name, String descriptor, String signature, String[] exceptions) {
            MethodVisitor next = super.visitMethod(access, name, descriptor, signature, exceptions);
            if (!PARSE.equals(name) || !PARSE_DESCRIPTOR.equals(descriptor)) {
                return next;
            }
            return new MethodVisitor(Opcodes.ASM9, next) {
                @Override
                public void visitCode() {
                    super.visitCode();
                    notifyListener(mv);
                }
            };
        }

        private static void notifyListener(MethodVisitor method) {
            method.visitMethodInsn(
                    Opcodes.INVOKESTATIC, "java/lang/System", "getProperties", "()Ljava/util/Properties;", false);
            method.visitLdcInsn(LISTENER);
            method.visitMethodInsn(
                    Opcodes.INVOKEVIRTUAL,
                    "java/util/Properties",
                    "get",
                    "(Ljava/lang/Object;)Ljava/lang/Object;",
                    false);
            method.visitTypeInsn(Opcodes.CHECKCAST, "java/util/function/BiConsumer");
            method.visitVarInsn(Opcodes.ALOAD, 0);
            method.visitVarInsn(Opcodes.ALOAD, 1);
            method.visitMethodInsn(
                    Opcodes.INVOKEVIRTUAL,
                    "com/mojang/brigadier/StringReader",
                    "getString",
                    "()Ljava/lang/String;",
                    false);
            method.visitMethodInsn(
                    Opcodes.INVOKEINTERFACE,
                    "java/util/function/BiConsumer",
                    "accept",
                    "(Ljava/lang/Object;Ljava/lang/Object;)V",
                    true);
        }
    }
}
