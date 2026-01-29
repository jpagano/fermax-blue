import { Dashboard } from "@/components/dashboard";
import { LoginForm } from "@/components/login-form";
import { AppProvider, useApp } from "@/contexts/app-context";
import "./App.css";

function AppContent() {
  const {
    state: { isAuthenticated },
  } = useApp();

  if (!isAuthenticated) {
    return <LoginForm />;
  }

  return <Dashboard />;
}

function App() {
  return (
    <AppProvider>
      <AppContent />
    </AppProvider>
  );
}

export default App;
