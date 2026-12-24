public final class Picker {
    public interface View {
        void show(String uri);
    }

    private View view;
    private int next;
    private int active;
    private String pending;

    public void attach(View v) {
        view = v;
        deliver();
    }

    public void detach(View v) {
        if (view == v) view = null;
    }

    public int begin() {
        next = Math.incrementExact(next);
        pending = null;
        active = next;
        return next;
    }

    public void result(int id, String uri) {
        if (id <= 0 || id != active) return;
        active = 0;
        pending = uri;
        deliver();
    }

    private void deliver() {
        if (pending == null || view == null) return;
        String uri = pending;
        pending = null;
        view.show(uri);
    }
}
