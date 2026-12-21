package hestia.agent;

import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

final class ServerJoinInjector extends ClassVisitor {
    private static final String CONSTRUCTOR = "<init>";

    private final String setter;
    private final String host;
    private final int port;

    ServerJoinInjector(ClassVisitor next, String setter, String host, int port) {
        super(Opcodes.ASM9, next);
        this.setter = setter;
        this.host = host;
        this.port = port;
    }

    @Override
    public MethodVisitor visitMethod(
            int access, String name, String descriptor, String signature, String[] exceptions) {
        MethodVisitor visitor = super.visitMethod(access, name, descriptor, signature, exceptions);
        if (!CONSTRUCTOR.equals(name) || visitor == null) {
            return visitor;
        }
        return new MethodVisitor(Opcodes.ASM9, visitor) {
            @Override
            public void visitInsn(int opcode) {
                if (opcode == Opcodes.RETURN) {
                    super.visitVarInsn(Opcodes.ALOAD, 0);
                    super.visitLdcInsn(host);
                    super.visitLdcInsn(port);
                    super.visitMethodInsn(
                            Opcodes.INVOKEVIRTUAL,
                            ServerJoinTransformer.TARGET,
                            setter,
                            ServerSetter.DESCRIPTOR,
                            false);
                }
                super.visitInsn(opcode);
            }
        };
    }
}
