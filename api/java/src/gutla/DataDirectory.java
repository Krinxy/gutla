// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla;

import java.nio.file.Path;
import java.nio.file.Paths;

public class DataDirectory {
    private final String override;
    private final String osName;
    private final String appData;
    private final String xdgDataHome;
    private final String userHome;

    public DataDirectory() {
        this.override = System.getenv("GUTLA_DATA_DIR");
        this.osName = System.getProperty("os.name", "").toLowerCase();
        this.appData = System.getenv("APPDATA");
        this.xdgDataHome = System.getenv("XDG_DATA_HOME");
        this.userHome = System.getProperty("user.home");
    }

    private boolean isWindows() {
        return osName.contains("win");
    }

    private Path windowsDirectory() {
        String base = appData != null && !appData.isEmpty() ? appData : userHome + "\\AppData\\Roaming";
        return Paths.get(base, "gutla");
    }

    private Path unixDirectory() {
        if (xdgDataHome != null && !xdgDataHome.isEmpty()) {
            return Paths.get(xdgDataHome, "gutla");
        }
        return Paths.get(userHome, ".local", "share", "gutla");
    }

    public Path resolve() {
        if (override != null && !override.isEmpty()) {
            return Paths.get(override);
        }
        return isWindows() ? windowsDirectory() : unixDirectory();
    }
}
