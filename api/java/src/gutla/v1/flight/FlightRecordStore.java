// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-10-01
// ---
package gutla.v1.flight;

import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.time.Instant;
import java.time.LocalDate;
import java.time.ZoneOffset;
import java.util.ArrayList;
import java.util.List;
import java.util.stream.Stream;

public class FlightRecordStore {
    private final Path directory;
    private final int retentionDays;
    private final FlightCsvCodec codec;
    private final String filePrefix;

    public FlightRecordStore(Path directory, int retentionDays) {
        this.directory = directory;
        this.retentionDays = retentionDays;
        this.codec = new FlightCsvCodec();
        this.filePrefix = "observations-";
    }

    private Path fileFor(LocalDate day) {
        return directory.resolve(filePrefix + day + ".csv");
    }

    private void appendLines(Path file, List<String> lines) throws IOException {
        boolean fresh = !Files.exists(file);
        List<String> output = new ArrayList<>();
        if (fresh) {
            output.add(codec.header);
        }
        output.addAll(lines);
        Files.write(file, output, StandardCharsets.UTF_8, StandardOpenOption.CREATE, StandardOpenOption.APPEND);
    }

    private void removeExpiredFiles() throws IOException {
        LocalDate oldest = LocalDate.now(ZoneOffset.UTC).minusDays(retentionDays);
        try (Stream<Path> files = Files.list(directory)) {
            for (Path file : (Iterable<Path>) files::iterator) {
                String name = file.getFileName().toString();
                if (!name.startsWith(filePrefix) || !name.endsWith(".csv")) {
                    continue;
                }
                String dayText = name.substring(filePrefix.length(), name.length() - 4);
                try {
                    if (LocalDate.parse(dayText).isBefore(oldest)) {
                        Files.delete(file);
                    }
                } catch (RuntimeException error) {
                    continue;
                }
            }
        }
    }

    private List<FlightObservation> readFile(Path file, Instant since) throws IOException {
        List<FlightObservation> rows = new ArrayList<>();
        if (!Files.exists(file)) {
            return rows;
        }
        List<String> lines = Files.readAllLines(file, StandardCharsets.UTF_8);
        for (int index = 1; index < lines.size(); index++) {
            FlightObservation observation = codec.decode(lines.get(index));
            if (observation != null && !observation.fetchedAt.isBefore(since)) {
                rows.add(observation);
            }
        }
        return rows;
    }

    public void addObservations(List<FlightObservation> observations) throws IOException {
        if (observations.isEmpty()) {
            return;
        }
        Files.createDirectories(directory);
        Instant fetchedAt = observations.get(0).fetchedAt;
        List<String> lines = new ArrayList<>();
        for (FlightObservation observation : observations) {
            lines.add(codec.encode(observation));
        }
        appendLines(fileFor(fetchedAt.atZone(ZoneOffset.UTC).toLocalDate()), lines);
        removeExpiredFiles();
    }

    public List<FlightObservation> getObservations(Instant since) throws IOException {
        List<FlightObservation> rows = new ArrayList<>();
        LocalDate today = LocalDate.now(ZoneOffset.UTC);
        for (LocalDate day = since.atZone(ZoneOffset.UTC).toLocalDate(); !day.isAfter(today); day = day.plusDays(1)) {
            rows.addAll(readFile(fileFor(day), since));
        }
        return rows;
    }

    public Instant getLatestFetchTime() throws IOException {
        Instant latest = null;
        List<FlightObservation> recent = getObservations(Instant.now().minusSeconds(48L * 3600L));
        for (FlightObservation observation : recent) {
            if (latest == null || observation.fetchedAt.isAfter(latest)) {
                latest = observation.fetchedAt;
            }
        }
        return latest;
    }
}
