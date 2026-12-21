package hestia.agent;

import java.util.ArrayList;
import java.util.List;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

final class ServerSetter extends ClassVisitor {
    static final String DESCRIPTOR = "(Ljava/lang/String;I)V";

    private final List<String> names = new ArrayList<>();

    private ServerSetter() {
        super(Opcodes.ASM9);
    }

    static String find(ClassReader reader) {
        ServerSetter finder = new ServerSetter();
        reader.accept(finder, ClassReader.SKIP_CODE | ClassReader.SKIP_DEBUG | ClassReader.SKIP_FRAMES);
        return finder.names.size() == 1 ? finder.names.get(0) : null;
    }

    @Override
    public MethodVisitor visitMethod(
            int access, String name, String descriptor, String signature, String[] exceptions) {
        boolean candidate = DESCRIPTOR.equals(descriptor)
                && (access & (Opcodes.ACC_STATIC | Opcodes.ACC_SYNTHETIC)) == 0
                && name.indexOf('$') < 0
                && name.charAt(0) != '<';
        if (candidate) {
            names.add(name);
        }
        return null;
    }
}
