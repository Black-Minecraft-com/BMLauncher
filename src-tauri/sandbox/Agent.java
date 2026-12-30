package bm.box;

import java.lang.instrument.ClassFileTransformer;
import java.lang.instrument.Instrumentation;
import java.security.ProtectionDomain;
import org.objectweb.asm.ClassReader;
import org.objectweb.asm.ClassVisitor;
import org.objectweb.asm.ClassWriter;
import org.objectweb.asm.Label;
import org.objectweb.asm.MethodVisitor;
import org.objectweb.asm.Opcodes;

public final class Agent implements ClassFileTransformer {
	private static final String LINKS = "sun/nio/fs/WindowsLinkSupport";
	private static final String DISK = "java/io/WinNTFileSystem";
	private static final String WINDOWS = "sun/nio/fs/WindowsNativeDispatcher";
	private static final String VOLUME = WINDOWS + "$VolumeInformation";
	private static final String PATH = "sun/nio/fs/WindowsPath";
	private static final String DENIED = "java/nio/file/AccessDeniedException";

	public static void premain(String args, Instrumentation game) throws Exception {
		Agent agent = new Agent();
		game.addTransformer(agent, true);
		for (String name : new String[] {LINKS, DISK, WINDOWS, VOLUME}) {
			try {
				game.retransformClasses(Class.forName(name.replace('/', '.')));
			} catch (ClassNotFoundException e) {
				continue;
			}
		}
		game.removeTransformer(agent);
	}

	@Override
	public byte[] transform(ClassLoader loader, String name, Class<?> type, ProtectionDomain domain, byte[] code) {
		if (!LINKS.equals(name) && !DISK.equals(name) && !WINDOWS.equals(name) && !VOLUME.equals(name)) return null;
		try {
			ClassReader reader = new ClassReader(code);
			ClassWriter writer = new ClassWriter(ClassWriter.COMPUTE_MAXS);
			reader.accept(new ClassVisitor(Opcodes.ASM9, writer) {
				@Override
				public MethodVisitor visitMethod(int access, String method, String desc, String sign, String[] thrown) {
					MethodVisitor next = super.visitMethod(access, method, desc, sign, thrown);
					if ((access & Opcodes.ACC_NATIVE) != 0) return next;
					if (DISK.equals(name)) return method.equals("getNameMax") || method.equals("getSpace") ? new Usual(next, desc) : next;
					if (VOLUME.equals(name)) return desc.equals("()Ljava/lang/String;") ? new Named(next, method.equals("fileSystemName") ? "NTFS" : "") : next;
					if (WINDOWS.equals(name)) return new NoVolume(next, method.equals("GetDiskFreeSpaceEx"));
					return method.equals("getRealPath") ? new Forgiving(next) : next;
				}
			}, ClassReader.EXPAND_FRAMES);
			return writer.toByteArray();
		} catch (Throwable e) {
			e.printStackTrace();
			return null;
		}
	}

	private static final class Usual extends MethodVisitor {
		private final MethodVisitor real;
		private final int locals;
		private final boolean space;

		Usual(MethodVisitor real, String desc) {
			super(Opcodes.ASM9);
			this.real = real;
			this.space = desc.endsWith("J");
			this.locals = 1 + org.objectweb.asm.Type.getArgumentTypes(desc).length;
		}

		@Override
		public void visitCode() {
			real.visitCode();
			if (space) {
				gameFolder(real);
				real.visitInsn(Opcodes.ICONST_0);
				real.visitTypeInsn(Opcodes.ANEWARRAY, "java/lang/String");
				real.visitMethodInsn(Opcodes.INVOKESTATIC, "java/nio/file/Paths", "get", "(Ljava/lang/String;[Ljava/lang/String;)Ljava/nio/file/Path;", false);
				real.visitMethodInsn(Opcodes.INVOKESTATIC, "java/nio/file/Files", "getFileStore", "(Ljava/nio/file/Path;)Ljava/nio/file/FileStore;", false);
				real.visitMethodInsn(Opcodes.INVOKEVIRTUAL, "java/nio/file/FileStore", "getUsableSpace", "()J", false);
				real.visitInsn(Opcodes.LRETURN);
			} else {
				real.visitIntInsn(Opcodes.SIPUSH, 255);
				real.visitInsn(Opcodes.IRETURN);
			}
			real.visitMaxs(2, locals);
			real.visitEnd();
		}
	}

	private static final class Named extends MethodVisitor {
		private final MethodVisitor real;
		private final String name;

		Named(MethodVisitor real, String name) {
			super(Opcodes.ASM9);
			this.real = real;
			this.name = name;
		}

		@Override
		public void visitCode() {
			real.visitCode();
			real.visitLdcInsn(name);
			real.visitInsn(Opcodes.ARETURN);
			real.visitMaxs(1, 1);
			real.visitEnd();
		}
	}

	private static void gameFolder(MethodVisitor code) {
		code.visitLdcInsn("user.dir");
		code.visitMethodInsn(Opcodes.INVOKESTATIC, "java/lang/System", "getProperty", "(Ljava/lang/String;)Ljava/lang/String;", false);
	}

	private static final class NoVolume extends MethodVisitor {
		private final boolean space;

		NoVolume(MethodVisitor next, boolean space) {
			super(Opcodes.ASM9, next);
			this.space = space;
		}

		@Override
		public void visitCode() {
			super.visitCode();
			if (!space) return;
			gameFolder(mv);
			super.visitVarInsn(Opcodes.ASTORE, 0);
		}

		@Override
		public void visitMethodInsn(int kind, String owner, String method, String desc, boolean face) {
			if (WINDOWS.equals(owner) && method.equals("GetVolumeInformation0")) {
				super.visitInsn(Opcodes.POP);
				super.visitInsn(Opcodes.POP2);
				return;
			}
			super.visitMethodInsn(kind, owner, method, desc, face);
		}
	}

	private static final class Forgiving extends MethodVisitor {
		private final Label from = new Label();
		private final Label to = new Label();

		Forgiving(MethodVisitor next) {
			super(Opcodes.ASM9, next);
		}

		@Override
		public void visitCode() {
			super.visitCode();
			super.visitLabel(from);
		}

		@Override
		public void visitMaxs(int stack, int locals) {
			super.visitLabel(to);
			super.visitTryCatchBlock(from, to, to, DENIED);
			super.visitFrame(Opcodes.F_NEW, 2, new Object[] {PATH, Opcodes.INTEGER}, 1, new Object[] {DENIED});
			super.visitInsn(Opcodes.POP);
			super.visitVarInsn(Opcodes.ALOAD, 0);
			super.visitMethodInsn(Opcodes.INVOKESTATIC, "java/nio/file/Files", "size", "(Ljava/nio/file/Path;)J", false);
			super.visitInsn(Opcodes.POP2);
			super.visitVarInsn(Opcodes.ALOAD, 0);
			super.visitMethodInsn(Opcodes.INVOKEINTERFACE, "java/nio/file/Path", "toAbsolutePath", "()Ljava/nio/file/Path;", true);
			super.visitMethodInsn(Opcodes.INVOKEINTERFACE, "java/nio/file/Path", "normalize", "()Ljava/nio/file/Path;", true);
			super.visitMethodInsn(Opcodes.INVOKEVIRTUAL, "java/lang/Object", "toString", "()Ljava/lang/String;", false);
			super.visitInsn(Opcodes.ARETURN);
			super.visitMaxs(stack, locals);
		}
	}
}
