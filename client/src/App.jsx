import { lazy, Suspense } from 'react';
import { Navigate, Outlet, Route, Routes, useLocation } from 'react-router-dom';
import Layout from './components/Layout.jsx';
import ErrorBoundary from './components/ErrorBoundary.jsx';
import { Spinner } from './components/ui.jsx';
import { useAuth } from './hooks/useAuth.jsx';
import * as stylex from '@stylexjs/stylex';
import { sketch, sketchDark } from './styles/tokens.stylex.js';
import { useTheme } from './hooks/useTheme.jsx';
import { legacyStudioUrl } from './pages/muscles/studioRoute.js';

// Tách route theo trang: dashboard không phải tải Three.js/Recharts của
// trang Cơ bắp 3D hay các trang nặng khác ngay từ lần đầu.
const Login = lazy(() => import('./pages/Login.jsx'));
const Register = lazy(() => import('./pages/Register.jsx'));
const ForgotPassword = lazy(() => import('./pages/ForgotPassword.jsx'));
const ResetPassword = lazy(() => import('./pages/ResetPassword.jsx'));
const Dashboard = lazy(() => import('./pages/Dashboard.jsx'));
const BodyLog = lazy(() => import('./pages/BodyLog.jsx'));
const Calculators = lazy(() => import('./pages/Calculators.jsx'));
const Research = lazy(() => import('./pages/Research.jsx'));
const Training = lazy(() => import('./pages/Training.jsx'));
const Learn = lazy(() => import('./pages/Learn.jsx'));
const NutritionPage = lazy(() => import('./pages/NutritionPage.jsx'));
const BodyAssessmentPage = lazy(() => import('./pages/BodyAssessmentPage.jsx'));
const MusclePage = lazy(() => import('./pages/MusclePage.jsx'));
const Settings = lazy(() => import('./pages/Settings.jsx'));
const Welcome = lazy(() => import('./pages/Welcome.jsx'));
const Studio = lazy(() => import('./pages/Studio.jsx'));
const GlassLab = lazy(() => import('./pages/GlassLab.jsx'));

function LegacyMovementRedirect() {
  const { search } = useLocation();
  return <Navigate replace to={legacyStudioUrl(search)} />;
}

function PageFallback() {
  return (
    <div className="grid min-h-[50vh] place-items-center">
      <Spinner className="h-8 w-8" />
    </div>
  );
}

const splashStyles = stylex.create({
  root: {
    minHeight: '100vh',
    display: 'grid',
    placeItems: 'center',
    backgroundColor: sketch.paper,
  },
  box: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    gap: 16,
  },
  mark: {
    width: 52,
    height: 52,
    display: 'grid',
    placeItems: 'center',
    backgroundColor: sketch.yellow,
    color: sketch.tintInk,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusCard,
    boxShadow: `4px 4px 0 ${sketch.shadow}`,
    fontFamily: sketch.fontSans,
    fontSize: 19,
    fontWeight: 900,
    fontStyle: 'italic',
  },
});

function Splash() {
  const { isDark } = useTheme();
  return (
    <div {...stylex.props(isDark ? sketchDark : null, splashStyles.root)}>
      <div {...stylex.props(splashStyles.box)}>
        <span {...stylex.props(splashStyles.mark)}>PT</span>
        <Spinner />
      </div>
    </div>
  );
}

function ProtectedLayout() {
  const { user, loading } = useAuth();
  const location = useLocation();
  if (loading) return <Splash />;
  if (!user) return <Navigate to="/login" replace />;
  // Tài khoản mới luôn xem trang giới thiệu công khai trước.
  if (user.onboardingRequired === true) {
    return <Navigate to="/" replace />;
  }
  return (
    <Layout>
      <ErrorBoundary key={location.pathname}>
        <Suspense fallback={<PageFallback />}>
          <Outlet />
        </Suspense>
      </ErrorBoundary>
    </Layout>
  );
}

export default function App() {
  return (
    <Routes>
      <Route
        path="/login"
        element={
          <Suspense fallback={<Splash />}>
            <Login />
          </Suspense>
        }
      />
      <Route
        path="/register"
        element={
          <Suspense fallback={<Splash />}>
            <Register />
          </Suspense>
        }
      />
      <Route
        path="/forgot-password"
        element={
          <Suspense fallback={<Splash />}>
            <ForgotPassword />
          </Suspense>
        }
      />
      <Route
        path="/reset-password"
        element={
          <Suspense fallback={<Splash />}>
            <ResetPassword />
          </Suspense>
        }
      />
      <Route
        path="/"
        element={
          <Suspense fallback={<Splash />}>
            <Welcome />
          </Suspense>
        }
      />
      <Route path="/welcome" element={<Navigate to="/" replace />} />

      <Route element={<ProtectedLayout />}>
        <Route path="/dashboard" element={<Dashboard />} />
        <Route path="/body-log" element={<BodyLog />} />
        <Route path="/body-assessment" element={<BodyAssessmentPage />} />
        <Route path="/muscles" element={<MusclePage />} />
        <Route path="/movements" element={<LegacyMovementRedirect />} />
        <Route path="/nutrition" element={<NutritionPage />} />
        <Route path="/research" element={<Research />} />
        <Route path="/training" element={<Training />} />
        <Route path="/learn" element={<Learn />} />
        <Route path="/calculators" element={<Calculators />} />
        <Route path="/settings" element={<Settings />} />
        <Route path="/studio" element={<Studio />} />
        <Route path="/glass-lab" element={<GlassLab />} />
      </Route>

      <Route path="*" element={<Navigate to="/" replace />} />
    </Routes>
  );
}
