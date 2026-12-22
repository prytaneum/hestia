package hestia.agent;

import java.lang.instrument.ClassFileTransformer;
import java.security.ProtectionDomain;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.Type;

final class JndiLookupDisabler implements ClassFileTransformer {
    private static final String TARGET = "org/apache/logging/log4j/core/lookup/JndiLookup";
    private static final String LOOKUP = "lookup";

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
            ClassWriter writer = new ClassWriter(0);
            new ClassReader(bytes).accept(new Disabler(writer), 0);
            return writer.toByteArray();
        } catch (Throwable failure) {
            System.err.println("[hestia] failed to disable Log4j JNDI lookups: " + failure);
            return null;
        }
    }

    private static final class Disabler extends ClassVisitor {
        Disabler(ClassVisitor next) {
            super(Opcodes.ASM9, next);
        }

        @Override
        public MethodVisitor visitMethod(
                int access, String name, String descriptor, String signature, String[] exceptions) {
            MethodVisitor method = super.visitMethod(access, name, descriptor, signature, exceptions);
            if (!LOOKUP.equals(name)) {
                return method;
            }
            method.visitCode();
            method.visitInsn(Opcodes.ACONST_NULL);
            method.visitInsn(Opcodes.ARETURN);
            method.visitMaxs(1, Type.getArgumentsAndReturnSizes(descriptor) >> 2);
            method.visitEnd();
            return null;
        }
    }
}
