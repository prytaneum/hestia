package hestia.agent;

import java.lang.instrument.ClassFileTransformer;
import java.security.ProtectionDomain;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

final class JlineInputTransformer implements ClassFileTransformer {
    private static final String TARGETS = "org/jline/terminal/";
    private static final String DESCRIPTOR = "java/io/FileDescriptor";
    private static final String STREAM = "java/io/FileInputStream";
    private static final String CONSTRUCTOR = "(Ljava/io/FileDescriptor;)V";

    @Override
    public byte[] transform(
            ClassLoader loader,
            String className,
            Class<?> redefined,
            ProtectionDomain domain,
            byte[] bytes) {
        if (className == null || !className.startsWith(TARGETS)) {
            return null;
        }
        try {
            ClassReader reader = new ClassReader(bytes);
            ClassWriter writer = new ClassWriter(reader, ClassWriter.COMPUTE_MAXS);
            Redirector redirector = new Redirector(writer);
            reader.accept(redirector, 0);
            return redirector.changed ? writer.toByteArray() : null;
        } catch (Throwable failure) {
            System.err.println("[hestia] could not redirect the input of " + className + ": " + failure);
            return null;
        }
    }

    private static final class Redirector extends ClassVisitor {
        private boolean changed;

        Redirector(ClassVisitor next) {
            super(Opcodes.ASM9, next);
        }

        @Override
        public MethodVisitor visitMethod(
                int access, String name, String descriptor, String signature, String[] exceptions) {
            MethodVisitor next = super.visitMethod(access, name, descriptor, signature, exceptions);
            return new MethodVisitor(Opcodes.ASM9, next) {
                private boolean input;

                @Override
                public void visitFieldInsn(int opcode, String owner, String field, String type) {
                    input = opcode == Opcodes.GETSTATIC && DESCRIPTOR.equals(owner) && "in".equals(field);
                    super.visitFieldInsn(opcode, owner, field, type);
                }

                @Override
                public void visitMethodInsn(
                        int opcode, String owner, String method, String type, boolean isInterface) {
                    super.visitMethodInsn(opcode, owner, method, type, isInterface);
                    if (input && STREAM.equals(owner) && CONSTRUCTOR.equals(type)) {
                        super.visitInsn(Opcodes.POP);
                        super.visitFieldInsn(
                                Opcodes.GETSTATIC, "java/lang/System", "in", "Ljava/io/InputStream;");
                        changed = true;
                    }
                    input = false;
                }
            };
        }
    }
}
