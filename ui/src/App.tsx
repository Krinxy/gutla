// ---
// Owner: Krinxy <dominic.bechtold@icloud.com>
// Contributors: Krinxy <dominic.bechtold@icloud.com>
// Last modified: 2026-09-23
// ---
import { HashRouter, Routes, Route } from "react-router-dom";
import { Sidebar } from "@/components/layout/Sidebar";
import { HomePage } from "@/pages/HomePage";
import { DashboardPage } from "@/pages/DashboardPage";
import { MarketsPage } from "@/pages/MarketsPage";
import { PortfolioPage } from "@/pages/PortfolioPage";
import { NewsfeedPage } from "@/pages/NewsfeedPage";
import { InfoHubPage } from "@/pages/InfoHubPage";
import { AlgorithmsPage } from "@/pages/AlgorithmsPage";
import { MlopsPage } from "@/pages/MlopsPage";
import { SettingsPage } from "@/pages/SettingsPage";

export function App() {
  return (
    <HashRouter>
      <div className="flex h-screen w-screen overflow-hidden bg-bg text-ink">
        <Sidebar />
        <main className="min-w-0 grow overflow-hidden">
          <Routes>
            <Route path="/" element={<HomePage />} />
            <Route path="/dashboard" element={<DashboardPage />} />
            <Route path="/markets" element={<MarketsPage />} />
            <Route path="/portfolio" element={<PortfolioPage />} />
            <Route path="/newsfeed" element={<NewsfeedPage />} />
            <Route path="/info-hub" element={<InfoHubPage />} />
            <Route path="/algorithms" element={<AlgorithmsPage />} />
            <Route path="/mlops" element={<MlopsPage />} />
            <Route path="/settings" element={<SettingsPage />} />
          </Routes>
        </main>
      </div>
    </HashRouter>
  );
}
