
import { MonitorList } from "./components/monitors/MonitorList";
import "./App.css";

function App() {
  return (
    <main className="app">
      <header className="app-header">
        <div><span className="eyebrow">HYPRLAND / DISPLAY CONTROL</span><h1>Display Manager</h1><p>Configure seus monitores conectados</p></div>
        <span className="connection"><i /> sessão local</span>
      </header>

      <MonitorList />
    </main>
  );
}

export default App;
