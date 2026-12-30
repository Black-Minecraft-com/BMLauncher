import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import org.objectweb.asm.*;
import org.objectweb.asm.commons.*;

public class Pack {
	static final Remapper OWN = new Remapper() {
		@Override
		public String map(String name) {
			return name.startsWith("org/objectweb/asm/") ? "bm/box/asm/" + name.substring(18) : name;
		}
	};

	static byte[] moved(byte[] code) {
		ClassWriter writer = new ClassWriter(0);
		new ClassReader(code).accept(new ClassRemapper(writer, OWN), 0);
		return writer.toByteArray();
	}

	static void put(JarOutputStream out, String name, byte[] body) throws IOException {
		JarEntry entry = new JarEntry(name);
		entry.setTime(315619200000L);
		out.putNextEntry(entry);
		out.write(body);
		out.closeEntry();
	}

	public static void main(String[] args) throws Exception {
		Manifest manifest = new Manifest();
		Attributes main = manifest.getMainAttributes();
		main.put(Attributes.Name.MANIFEST_VERSION, "1.0");
		main.putValue("Premain-Class", "bm.box.Agent");
		main.putValue("Can-Retransform-Classes", "true");
		ByteArrayOutputStream head = new ByteArrayOutputStream();
		manifest.write(head);
		TreeMap<String, byte[]> classes = new TreeMap<>();
		try (JarFile asm = new JarFile(args[0])) {
			for (JarEntry e : Collections.list(asm.entries())) {
				if (!e.getName().startsWith("org/") || !e.getName().endsWith(".class")) continue;
				byte[] code = moved(asm.getInputStream(e).readAllBytes());
				classes.put(new ClassReader(code).getClassName() + ".class", code);
			}
		}
		try (var files = Files.walk(Path.of(args[1]))) {
			for (Path p : files.filter(p -> p.toString().endsWith(".class")).toList()) {
				byte[] code = moved(Files.readAllBytes(p));
				classes.put(new ClassReader(code).getClassName() + ".class", code);
			}
		}
		try (JarOutputStream out = new JarOutputStream(Files.newOutputStream(Path.of(args[2])))) {
			put(out, "META-INF/MANIFEST.MF", head.toByteArray());
			put(out, "META-INF/ASM-LICENSE.txt", Files.readAllBytes(Path.of(args[3])));
			for (var e : classes.entrySet()) put(out, e.getKey(), e.getValue());
		}
	}
}
