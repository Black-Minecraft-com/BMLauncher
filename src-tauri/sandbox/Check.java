package bm.box;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.RandomAccessFile;
import java.nio.file.Files;
import java.nio.file.StandardCopyOption;

public final class Check {
	public static void main(String[] args) {
		File game = new File(args[0]);
		boolean fine = saves(game) && saves(new File(System.getProperty("java.io.tmpdir")));
		File[] worlds = new File(game, "saves").listFiles();
		for (File world : worlds == null ? new File[0] : worlds) {
			if (world.isDirectory()) fine &= saves(world) && opens(new File(world, "level.dat"));
		}
		System.exit(fine ? 0 : 1);
	}

	private static boolean saves(File folder) {
		File fresh = null;
		File old = null;
		try {
			old = File.createTempFile("bm-box", ".old", folder);
			fresh = File.createTempFile("bm-box", ".new", folder);
			FileOutputStream out = new FileOutputStream(fresh);
			out.write(7);
			out.close();
			Files.move(fresh.toPath(), old.toPath(), StandardCopyOption.REPLACE_EXISTING);
			return old.length() == 1;
		} catch (IOException e) {
			return failed(folder, e);
		} finally {
			if (fresh != null) fresh.delete();
			if (old != null) old.delete();
		}
	}

	private static boolean opens(File file) {
		if (!file.isFile()) return true;
		try {
			new RandomAccessFile(file, "rw").close();
			return true;
		} catch (IOException e) {
			return failed(file, e);
		}
	}

	private static boolean failed(File where, IOException e) {
		System.err.println(where.getName() + ": " + e.getClass().getSimpleName());
		return false;
	}
}
