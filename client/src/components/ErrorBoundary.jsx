import { Component } from 'react';
import * as stylex from '@stylexjs/stylex';
import { sketch, sketchDark } from '../styles/tokens.stylex.js';
import { useTheme } from '../hooks/useTheme.jsx';
import { Button, Card } from './ui.jsx';
import { captureClientException } from '../lib/monitoring.js';

const styles = stylex.create({
  wrap: {
    maxWidth: 512,
    marginLeft: 'auto',
    marginRight: 'auto',
    paddingTop: 80,
    paddingBottom: 80,
    textAlign: 'center',
  },
  title: {
    margin: 0,
    fontFamily: sketch.fontSans,
    fontSize: 20,
    fontWeight: 900,
    lineHeight: 1.3,
    color: sketch.ink,
  },
  message: {
    marginTop: 8,
    marginBottom: 0,
    fontSize: 13,
    lineHeight: 1.6,
    color: sketch.inkSoft,
    overflowWrap: 'anywhere',
  },
  action: {
    marginTop: 20,
    display: 'flex',
    justifyContent: 'center',
  },
});

function useIsDarkSafe() {
  try {
    return useTheme().isDark;
  } catch {
    return false;
  }
}

function ErrorFallback({ error, onReload }) {
  const isDark = useIsDarkSafe();
  return (
    <div {...stylex.props(isDark ? sketchDark : null)}>
      <div {...stylex.props(styles.wrap)}>
        <Card>
          <h1 {...stylex.props(styles.title)}>Có lỗi hiển thị trang này</h1>
          <p {...stylex.props(styles.message)}>{error?.message || 'Lỗi không xác định'}</p>
          <div {...stylex.props(styles.action)}>
            <Button onClick={onReload}>Tải lại trang</Button>
          </div>
        </Card>
      </div>
    </div>
  );
}

export default class ErrorBoundary extends Component {
  constructor(props) {
    super(props);
    this.state = { error: null };
  }

  static getDerivedStateFromError(error) {
    return { error };
  }

  componentDidCatch(error, info) {
    console.error('UI error:', error, info);
    captureClientException(error, { componentStack: info?.componentStack });
  }

  render() {
    if (this.state.error) {
      return (
        <ErrorFallback
          error={this.state.error}
          onReload={() => {
            this.setState({ error: null });
            window.location.reload();
          }}
        />
      );
    }
    return this.props.children;
  }
}
