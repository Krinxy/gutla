// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import { appMode } from "@/lib/config";
import { apiGet } from "@/lib/apiClient";

export type FlightClusterSignal = {
  location: string;
  lat: number;
  lng: number;
  headingDegrees: number;
  aircraftCount: number;
  notablePassengerEstimate: number;
  detectedAt: string;
  source: string;
};

const mockFlightClusters: FlightClusterSignal[] = [
  {
    location: "Zurich, Switzerland",
    lat: 47.45,
    lng: 8.56,
    headingDegrees: 210,
    aircraftCount: 4,
    notablePassengerEstimate: 6,
    detectedAt: "2026-09-23T06:45:00Z",
    source: "mock",
  },
  {
    location: "Monaco / Nice, France",
    lat: 43.66,
    lng: 7.22,
    headingDegrees: 95,
    aircraftCount: 7,
    notablePassengerEstimate: 11,
    detectedAt: "2026-09-23T05:10:00Z",
    source: "mock",
  },
  {
    location: "Davos, Switzerland",
    lat: 46.8,
    lng: 9.84,
    headingDegrees: 320,
    aircraftCount: 9,
    notablePassengerEstimate: 15,
    detectedAt: "2026-09-22T22:30:00Z",
    source: "mock",
  },
  {
    location: "London Luton, United Kingdom",
    lat: 51.87,
    lng: -0.37,
    headingDegrees: 140,
    aircraftCount: 3,
    notablePassengerEstimate: 4,
    detectedAt: "2026-09-22T19:05:00Z",
    source: "mock",
  },
  {
    location: "Ibiza, Spain",
    lat: 38.87,
    lng: 1.37,
    headingDegrees: 60,
    aircraftCount: 5,
    notablePassengerEstimate: 8,
    detectedAt: "2026-09-22T16:20:00Z",
    source: "mock",
  },
];

export async function getFlightClusters(): Promise<FlightClusterSignal[]> {
  if (appMode === "mock") {
    return mockFlightClusters;
  }
  try {
    return await apiGet<FlightClusterSignal[]>("/agentic/flight-clusters");
  } catch {
    return mockFlightClusters;
  }
}
