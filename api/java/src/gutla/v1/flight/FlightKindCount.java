// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

public class FlightKindCount {
    public final String kind;
    public final String label;
    public final int count;

    public FlightKindCount(String kind, String label, int count) {
        this.kind = kind;
        this.label = label;
        this.count = count;
    }
}
