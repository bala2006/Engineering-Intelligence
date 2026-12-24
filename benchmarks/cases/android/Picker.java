public final class Picker {
    public interface View {
        void show(String uri);
    }

    private View view;
    private int next;

    public void attach(View v) { view = v; }
    public void detach(View v) { view = null; }
    public int begin() { return ++next; }

    public void result(int id, String uri) {
        if (view != null) view.show(uri);
    }
}
