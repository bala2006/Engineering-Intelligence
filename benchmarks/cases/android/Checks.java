import java.util.*;

public final class Checks {
    static void preserve_direct() {
        Picker p = new Picker();
        List<String> seen = new ArrayList<>();
        p.attach(seen::add);
        int id = p.begin();
        assert id > 0;
        p.result(id, "one");
        assert seen.equals(List.of("one"));
    }

    static void feature_rotation() {
        Picker p = new Picker();
        List<String> seen = new ArrayList<>();
        Picker.View first = v -> seen.add("old"), second = seen::add;
        p.attach(first);
        int id = p.begin();
        p.detach(first);
        p.result(id, "one");
        assert seen.isEmpty();
        p.attach(second);
        p.detach(first);
        p.result(p.begin(), "two");
        p.attach(second);
        assert seen.equals(List.of("one", "two"));
    }

    static void feature_supersede() {
        Picker p = new Picker();
        List<String> seen = new ArrayList<>();
        int a = p.begin();
        p.result(a, "queued");
        int b = p.begin();
        assert a != b;
        p.attach(v -> {
            seen.add(v);
            if (seen.size() == 1) p.result(b, "reentrant");
        });
        p.result(a, "late");
        p.result(b, "new");
        p.result(b, "duplicate");
        assert seen.equals(List.of("new"));
    }

    public static void main(String[] names) throws ReflectiveOperationException {
        for (String name : names) {
            try {
                Checks.class.getDeclaredMethod(name).invoke(null);
                System.out.println(name + " PASS");
            } catch (java.lang.reflect.InvocationTargetException failure) {
                System.out.println(name + " FAIL " + failure.getCause());
            }
        }
    }
}
