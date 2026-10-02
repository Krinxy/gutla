// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import gutla.Settings;

public class FlightTickMain {
    public static void main(String[] args) throws Exception {
        Settings settings = new Settings();
        int stored = new FlightRouter(settings).getRunner().run();
        System.out.println(stored < 0 ? "flight tick skipped, last record is recent" : "flight tick stored " + stored + " observations");
    }
}
