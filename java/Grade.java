import javax.swing.*;
import java.awt.*;
import java.awt.event.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import java.util.List;

/** Protótipo da grade (Fase 3) em Java/Swing: CSV compacto + pintura só das células visíveis. */
public class Grade {
    static final int ROW_H = 24, HEAD_H = 28, GUTTER_W = 60, COL_W = 140;
    static final Color BG = new Color(24, 26, 31), BG_ALT = new Color(28, 30, 36), HEAD_BG = new Color(32, 35, 42),
            LINE = new Color(44, 48, 57), TEXT = new Color(214, 218, 226), DIM = new Color(128, 134, 148),
            SEL = new Color(40, 70, 120, 90), EDGE = new Color(92, 150, 235);

    /** Todo o texto em um único char[] + fim (int) por célula. */
    static class Table {
        char[] data = new char[1 << 16]; int len = 0;
        int[] ends = new int[1 << 12]; int n = 0;
        int cols, rows; String[] headers;

        void addCell(CharSequence s) {
            if (len + s.length() > data.length) data = Arrays.copyOf(data, Math.max(data.length * 2, len + s.length()));
            for (int i = 0; i < s.length(); i++) data[len++] = s.charAt(i);
            if (n == ends.length) ends = Arrays.copyOf(ends, n * 2);
            ends[n++] = len;
        }
        String cell(int r, int c) { int i = r * cols + c; int s = i == 0 ? 0 : ends[i - 1]; return new String(data, s, ends[i] - s); }
        long heapBytes() { return (long) len * 2 + (long) n * 4; }

        static List<String> parse(String line) {
            List<String> out = new ArrayList<>(); StringBuilder sb = new StringBuilder(); boolean q = false;
            for (int i = 0; i < line.length(); i++) {
                char ch = line.charAt(i);
                if (q) { if (ch == '"') { if (i + 1 < line.length() && line.charAt(i + 1) == '"') { sb.append('"'); i++; } else q = false; } else sb.append(ch); }
                else if (ch == '"') q = true; else if (ch == ',') { out.add(sb.toString()); sb.setLength(0); } else sb.append(ch);
            }
            out.add(sb.toString()); return out;
        }
        static Table load(Path p) throws IOException {
            Table t = new Table();
            try (BufferedReader r = Files.newBufferedReader(p, StandardCharsets.UTF_8)) {
                List<String> h = parse(r.readLine()); t.cols = h.size(); t.headers = h.toArray(new String[0]);
                String line;
                while ((line = r.readLine()) != null) {
                    List<String> f = parse(line);
                    for (int c = 0; c < t.cols; c++) t.addCell(c < f.size() ? f.get(c) : "");
                    t.rows++;
                }
            }
            t.data = Arrays.copyOf(t.data, t.len); t.ends = Arrays.copyOf(t.ends, t.n);
            return t;
        }
    }

    static class Canvas extends JComponent {
        Table t; int cr, cc, ar, ac;
        Canvas(Table t) {
            this.t = t; setFocusable(true); setOpaque(true);
            setPreferredSize(new Dimension(GUTTER_W + t.cols * COL_W, (int) Math.min(Integer.MAX_VALUE, HEAD_H + (long) t.rows * ROW_H)));
            MouseAdapter m = new MouseAdapter() {
                public void mousePressed(MouseEvent e) { requestFocusInWindow(); pick(e, !e.isShiftDown()); }
                public void mouseDragged(MouseEvent e) { pick(e, false); }
            };
            addMouseListener(m); addMouseMotionListener(m);
            addKeyListener(new KeyAdapter() {
                public void keyPressed(KeyEvent e) {
                    int dr = 0, dc = 0; boolean home = false, end = false;
                    switch (e.getKeyCode()) {
                        case KeyEvent.VK_DOWN -> dr = 1; case KeyEvent.VK_UP -> dr = -1;
                        case KeyEvent.VK_RIGHT -> dc = 1; case KeyEvent.VK_LEFT -> dc = -1;
                        case KeyEvent.VK_PAGE_DOWN -> dr = 30; case KeyEvent.VK_PAGE_UP -> dr = -30;
                        case KeyEvent.VK_HOME -> { if (e.isControlDown()) home = true; else dc = -t.cols; }
                        case KeyEvent.VK_END -> { if (e.isControlDown()) end = true; else dc = t.cols; }
                        default -> { return; }
                    }
                    int r = cr + dr, c = cc + dc;
                    if (home) { r = 0; c = 0; } if (end) { r = t.rows - 1; c = t.cols - 1; }
                    cr = Math.max(0, Math.min(t.rows - 1, r)); cc = Math.max(0, Math.min(t.cols - 1, c));
                    if (!e.isShiftDown()) { ar = cr; ac = cc; }
                    scrollRectToVisible(cell(cr, cc)); repaint(); e.consume();
                }
            });
            setFocusTraversalKeysEnabled(false);
        }
        Rectangle cell(int r, int c) { return new Rectangle(GUTTER_W + c * COL_W, HEAD_H + r * ROW_H, COL_W, ROW_H); }
        void pick(MouseEvent e, boolean anchor) {
            int r = (e.getY() - HEAD_H) / ROW_H, c = (e.getX() - GUTTER_W) / COL_W;
            if (e.getY() < HEAD_H || e.getX() < GUTTER_W) return;
            cr = Math.max(0, Math.min(t.rows - 1, r)); cc = Math.max(0, Math.min(t.cols - 1, c));
            if (anchor) { ar = cr; ac = cc; } repaint();
        }
        @Override protected void paintComponent(Graphics g0) {
            Graphics2D g = (Graphics2D) g0; g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
            Rectangle vp = g.getClipBounds(); g.setColor(BG); g.fillRect(vp.x, vp.y, vp.width, vp.height);
            g.setFont(new Font("SansSerif", Font.PLAIN, 13)); FontMetrics fm = g.getFontMetrics();
            int first = Math.max(0, (vp.y - HEAD_H) / ROW_H), last = Math.min(t.rows, (vp.y + vp.height) / ROW_H + 1);
            int c0 = Math.max(0, (vp.x - GUTTER_W) / COL_W), c1 = Math.min(t.cols, (vp.x + vp.width) / COL_W + 1);
            int rlo = Math.min(ar, cr), rhi = Math.max(ar, cr), klo = Math.min(ac, cc), khi = Math.max(ac, cc);
            for (int r = first; r < last; r++) for (int c = c0; c < c1; c++) {
                Rectangle b = cell(r, c);
                g.setColor(r % 2 == 0 ? BG : BG_ALT); g.fillRect(b.x, b.y, b.width, b.height);
                if (r >= rlo && r <= rhi && c >= klo && c <= khi) { g.setColor(SEL); g.fillRect(b.x, b.y, b.width, b.height); }
                g.setColor(LINE); g.drawLine(b.x + b.width - 1, b.y, b.x + b.width - 1, b.y + b.height);
                Shape old = g.getClip(); g.clipRect(b.x, b.y, b.width - 1, b.height);
                g.setColor(TEXT); g.drawString(t.cell(r, c), b.x + 8, b.y + (ROW_H + fm.getAscent() - fm.getDescent()) / 2);
                g.setClip(old);
            }
            Rectangle b = cell(cr, cc); g.setColor(EDGE); g.setStroke(new BasicStroke(2)); g.drawRect(b.x, b.y, b.width - 1, b.height - 1);
            g.setStroke(new BasicStroke(1));
            // números de linha e cabeçalho fixos (acompanham a janela de rolagem)
            Rectangle vis = getVisibleRect();
            for (int r = first; r < last; r++) {
                g.setColor(HEAD_BG); g.fillRect(vis.x, HEAD_H + r * ROW_H, GUTTER_W, ROW_H);
                g.setColor(r >= rlo && r <= rhi ? TEXT : DIM); String s = String.valueOf(r + 1);
                g.drawString(s, vis.x + GUTTER_W - 8 - fm.stringWidth(s), HEAD_H + r * ROW_H + (ROW_H + fm.getAscent() - fm.getDescent()) / 2);
            }
            g.setColor(HEAD_BG); g.fillRect(vis.x, vis.y, vis.width, HEAD_H);
            g.setFont(new Font("SansSerif", Font.PLAIN, 12));
            for (int c = c0; c < c1; c++) {
                g.setColor(LINE); g.drawLine(GUTTER_W + (c + 1) * COL_W - 1, vis.y, GUTTER_W + (c + 1) * COL_W - 1, vis.y + HEAD_H);
                g.setColor(c >= klo && c <= khi ? TEXT : DIM); g.drawString(t.headers[c], GUTTER_W + c * COL_W + 8, vis.y + 18);
            }
            g.setColor(LINE); g.drawLine(vis.x, vis.y + HEAD_H, vis.x + vis.width, vis.y + HEAD_H);
        }
    }

    static String rssMb() {
        Runtime rt = Runtime.getRuntime(); return String.format("%.0f MB (heap JVM)", (rt.totalMemory() - rt.freeMemory()) / 1048576.0);
    }

    public static void main(String[] a) throws Exception {
        if (a.length >= 2 && a[0].equals("--bench")) {
            long t0 = System.nanoTime(); Table t = Table.load(Path.of(a[1]));
            System.gc();
            System.out.printf("linhas=%d colunas=%d abriu_ms=%d dados_MB=%.1f heap_usado=%s%n", t.rows, t.cols,
                    (System.nanoTime() - t0) / 1_000_000, t.heapBytes() / 1048576.0, rssMb());
            return;
        }
        long t0 = System.nanoTime(); Table t = Table.load(Path.of(a[0])); long ms = (System.nanoTime() - t0) / 1_000_000;
        SwingUtilities.invokeLater(() -> {
            JFrame f = new JFrame("Grade (Java)"); Canvas c = new Canvas(t);
            JScrollPane sp = new JScrollPane(c); sp.getVerticalScrollBar().setUnitIncrement(ROW_H * 3);
            sp.getViewport().setBackground(BG); sp.setBorder(null);
            JLabel st = new JLabel(String.format("  %d linhas × %d colunas  |  abriu em %d ms  |  dados %.1f MB  |  %s",
                    t.rows, t.cols, ms, t.heapBytes() / 1048576.0, rssMb()));
            f.add(sp); f.add(st, BorderLayout.SOUTH); f.setSize(1100, 700); f.setDefaultCloseOperation(JFrame.EXIT_ON_CLOSE);
            f.setVisible(true); c.requestFocusInWindow();
        });
    }
}
