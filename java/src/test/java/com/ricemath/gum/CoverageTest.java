package com.ricemath.gum;

import java.io.IOException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Lists the functions of the C header and fails when one has no Java method. Run from the repository root.
 */
public final class CoverageTest {
    private CoverageTest() {
    }

    private static String lowerCamel(final String core) {
        final String[] parts = core.split("_");
        final StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    /**
     * Runs the test.
     *
     * @param args none
     * @throws IOException when a file cannot be read
     */
    public static void main(final String[] args) throws IOException {
        final String header = Files.readString(Path.of("capi/include/ricemath_gum.h"));
        final Set<String> names = new HashSet<>();
        final Matcher m = Pattern.compile("(?m)^(?:int32_t|const char \\*) ?(rm_gum_\\w+)\\(").matcher(header);
        while (m.find()) {
            names.add(m.group(1));
        }
        final List<String> failures = new ArrayList<>();
        if (names.size() < 80) {
            failures.add("too few functions found in the header: " + names.size());
        }
        final Set<String> methods = new HashSet<>();
        final java.util.Map<String, Integer> count = new java.util.HashMap<>();
        for (Method method : Gum.class.getDeclaredMethods()) {
            if (java.lang.reflect.Modifier.isPublic(method.getModifiers())) {
                methods.add(method.getName());
                count.merge(method.getName(), 1, Integer::sum);
            }
        }
        for (String name : names) {
            // The number forms of this language come with their own task.
            if ((name.endsWith("_ratio") && names.contains(name.substring(0, name.length() - 6)))
                    || (name.endsWith("_i64") && names.contains(name.substring(0, name.length() - 4)))) {
                continue;
            }
            // The number forms of this language come with their own task.
            if ((name.endsWith("_ratio") && names.contains(name.substring(0, name.length() - 6)))
                    || (name.endsWith("_i64") && names.contains(name.substring(0, name.length() - 4)))) {
                continue;
            }
            final String core = name.substring("rm_gum_".length());
            final boolean f32 = core.endsWith("_f32");
            final String base = lowerCamel(f32 ? core.substring(0, core.length() - 4) : core);
            boolean found;
            if (f32) {
                found = methods.contains(base + "F32")
                        || count.getOrDefault(base, 0) >= 2;
            } else {
                found = methods.contains(base);
            }
            if (!found) {
                failures.add("no Java method: " + name);
            }
        }
        if (!failures.isEmpty()) {
            failures.forEach(System.err::println);
            System.exit(1);
        }
        System.out.println("CoverageTest ok: " + names.size() + " functions");
    }
}
