// Prints everything public of the Java library, one line for each thing. tools/api_check.py compares it with tests/api/java.txt.
// The arguments are the names of the classes. Java 8.
import java.lang.reflect.Constructor;
import java.lang.reflect.Field;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;

public class ApiList {
    static String name(String text) {
        return text.replace("io.github.jeka8833.blendshaperouter.", "").replaceAll("\\bjava\\.[a-z.]+\\.", "").replace('$', '.');
    }

    public static void main(String[] args) throws Exception {
        for (String file : args) {
            Class<?> c = Class.forName("io.github.jeka8833.blendshaperouter." + file);
            if (!Modifier.isPublic(c.getModifiers())) continue;
            String type = name(c.getName());
            if (c.isEnum()) {
                Field number = c.getField("value");
                for (Object value : c.getEnumConstants()) System.out.println("enum " + type + "." + value + " = " + number.get(value));
                continue;
            }
            System.out.println(name(c.toGenericString()) + (c.getSuperclass() == null || c.getSuperclass() == Object.class ? "" : " extends " + name(c.getSuperclass().getName())));
            for (Class<?> i : c.getInterfaces()) System.out.println(type + " implements " + name(i.getName()));
            for (Constructor<?> x : c.getConstructors()) System.out.println(type + ": " + name(x.toGenericString()));
            for (Field f : c.getDeclaredFields()) {
                if (Modifier.isPublic(f.getModifiers())) System.out.println(type + ": " + name(f.toGenericString()));
            }
            for (Method m : c.getDeclaredMethods()) {
                boolean ours = Modifier.isPublic(m.getModifiers()) && !m.isSynthetic();
                if (ours && !m.getName().matches("equals|hashCode|toString")) System.out.println(type + ": " + name(m.toGenericString()));
            }
            try {
                Object defaults = c.getMethod("defaults").invoke(null);
                for (Field f : c.getDeclaredFields()) {
                    if (Modifier.isPublic(f.getModifiers())) System.out.println("default " + type + "." + f.getName() + " = " + f.get(defaults));
                }
            } catch (NoSuchMethodException e) {
                // Not a record with settings.
            }
        }
    }
}
