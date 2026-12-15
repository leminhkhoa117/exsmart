import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useRef,
  useState,
} from 'react';
import * as stylex from '@stylexjs/stylex';
import { sketch, sketchDark } from '../styles/tokens.stylex.js';
import { useTheme } from '../hooks/useTheme.jsx';
import { Button, Icon, Portal } from './ui.jsx';

const DialogContext = createContext(null);

const styles = stylex.create({
  overlay: {
    position: 'fixed',
    inset: 0,
    zIndex: 70,
    display: 'flex',
    alignItems: 'flex-end',
    justifyContent: 'center',
    backgroundColor: 'rgba(24, 21, 17, 0.62)',
    '@media (min-width: 640px)': { alignItems: 'center', padding: 16 },
  },
  panel: {
    width: '100%',
    maxWidth: 448,
    maxHeight: '92dvh',
    overflowY: 'auto',
    overscrollBehavior: 'contain',
    backgroundColor: sketch.surface,
    color: sketch.ink,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderTopLeftRadius: 22,
    borderTopRightRadius: 22,
    boxShadow: `5px 5px 0 ${sketch.shadow}`,
    paddingTop: 20,
    paddingLeft: 20,
    paddingRight: 20,
    paddingBottom: 'calc(1.25rem + env(safe-area-inset-bottom))',
    '@media (min-width: 640px)': { borderRadius: sketch.radiusCard },
  },
  head: { display: 'flex', alignItems: 'flex-start', gap: 12 },
  toneIcon: {
    display: 'grid',
    placeItems: 'center',
    width: 36,
    height: 36,
    flexShrink: 0,
    borderWidth: 2,
    borderStyle: 'solid',
    borderColor: sketch.ink,
    borderRadius: sketch.radiusPill,
  },
  toneDanger: { backgroundColor: sketch.redSoft, color: sketch.dangerText },
  toneInfo: { backgroundColor: sketch.blueSoft, color: sketch.ink },
  content: { minWidth: 0, flexGrow: 1, flexShrink: 1 },
  title: {
    margin: 0,
    fontFamily: sketch.fontSans,
    fontSize: 16,
    fontWeight: 800,
    lineHeight: 1.3,
    color: sketch.ink,
  },
  message: {
    marginTop: 6,
    marginBottom: 0,
    whiteSpace: 'pre-line',
    fontSize: 13,
    lineHeight: 1.6,
    color: sketch.inkSoft,
  },
  promptWrap: { marginTop: 14 },
  actions: {
    marginTop: 20,
    display: 'flex',
    flexWrap: 'wrap',
    justifyContent: 'flex-end',
    gap: 8,
  },
});

/** Đọc isDark an toàn: provider có thể được render ngoài ThemeProvider (test/lab). */
function useIsDarkSafe() {
  try {
    return useTheme().isDark;
  } catch {
    return false;
  }
}

function normalizeOptions(options) {
  if (typeof options === 'string') return { message: options };
  return options || {};
}

/**
 * Hộp thoại xác nhận/nhập liệu dùng chung, thay cho window.confirm/prompt.
 * Trả về Promise<boolean> cho confirm, Promise<string|null> cho prompt.
 */
export function DialogProvider({ children }) {
  const [dialog, setDialog] = useState(null);
  const inputRef = useRef(null);
  const isDark = useIsDarkSafe();

  const close = useCallback((result) => {
    setDialog((current) => {
      if (!current) return null;
      current.resolve?.(result);
      return null;
    });
  }, []);

  const confirm = useCallback((options) => {
    const opts = normalizeOptions(options);
    return new Promise((resolve) => {
      setDialog((current) => {
        current?.resolve?.(false);
        return {
          kind: 'confirm',
          title: opts.title || 'Xác nhận',
          message: opts.message || '',
          confirmLabel: opts.confirmLabel || 'Xác nhận',
          cancelLabel: opts.cancelLabel || 'Hủy',
          tone: opts.tone || 'danger',
          resolve,
        };
      });
    });
  }, []);

  const prompt = useCallback((options) => {
    const opts = normalizeOptions(options);
    return new Promise((resolve) => {
      setDialog((current) => {
        current?.resolve?.(null);
        return {
          kind: 'prompt',
          title: opts.title || 'Nhập thông tin',
          message: opts.message || '',
          label: opts.label || '',
          placeholder: opts.placeholder || '',
          maxLength: opts.maxLength || 500,
          multiline: Boolean(opts.multiline),
          confirmLabel: opts.confirmLabel || 'Lưu',
          cancelLabel: opts.cancelLabel || 'Hủy',
          value: opts.defaultValue ?? '',
          resolve,
        };
      });
    });
  }, []);

  const alert = useCallback((options) => {
    const opts = normalizeOptions(options);
    return new Promise((resolve) => {
      setDialog((current) => {
        current?.resolve?.(null);
        return {
          kind: 'alert',
          title: opts.title || 'Thông báo',
          message: opts.message || '',
          confirmLabel: opts.confirmLabel || 'OK',
          tone: opts.tone || 'info',
          resolve,
        };
      });
    });
  }, []);

  useEffect(() => {
    if (!dialog) return undefined;
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = 'hidden';
    const timer = window.setTimeout(() => inputRef.current?.focus(), 30);
    const onKey = (event) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        close(dialog.kind === 'prompt' ? null : false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      window.clearTimeout(timer);
      window.removeEventListener('keydown', onKey);
      document.body.style.overflow = previousOverflow;
    };
  }, [dialog, close]);

  const submit = () => {
    if (!dialog) return;
    if (dialog.kind === 'prompt') close(dialog.value);
    else close(dialog.kind === 'confirm' ? true : null);
  };

  const cancel = () => {
    if (!dialog) return;
    close(dialog.kind === 'prompt' ? null : false);
  };

  const danger = dialog?.tone === 'danger';
  const value = { confirm, prompt, alert };

  return (
    <DialogContext.Provider value={value}>
      {children}
      {dialog && (
        <Portal>
          <div
            {...stylex.props(isDark ? sketchDark : null, styles.overlay)}
            onMouseDown={(event) => {
              if (event.target === event.currentTarget) cancel();
            }}
          >
            <div
              role="dialog"
              aria-modal="true"
              aria-labelledby="app-dialog-title"
              {...stylex.props(styles.panel)}
              onMouseDown={(event) => event.stopPropagation()}
            >
              <div {...stylex.props(styles.head)}>
                <span {...stylex.props(styles.toneIcon, danger ? styles.toneDanger : styles.toneInfo)}>
                  <Icon name={danger ? 'alert' : 'info'} className="h-4 w-4" />
                </span>
                <div {...stylex.props(styles.content)}>
                  <h2 id="app-dialog-title" {...stylex.props(styles.title)}>
                    {dialog.title}
                  </h2>
                  {dialog.message && (
                    <p {...stylex.props(styles.message)}>{dialog.message}</p>
                  )}

                  {dialog.kind === 'prompt' && (
                    <div {...stylex.props(styles.promptWrap)}>
                      {dialog.label && (
                        <label className="label" htmlFor="app-dialog-input">
                          {dialog.label}
                        </label>
                      )}
                      {dialog.multiline ? (
                        <textarea
                          id="app-dialog-input"
                          ref={inputRef}
                          className="input min-h-[90px]"
                          value={dialog.value}
                          placeholder={dialog.placeholder}
                          maxLength={dialog.maxLength}
                          onChange={(event) =>
                            setDialog((current) =>
                              current ? { ...current, value: event.target.value } : current,
                            )
                          }
                        />
                      ) : (
                        <input
                          id="app-dialog-input"
                          ref={inputRef}
                          className="input"
                          value={dialog.value}
                          placeholder={dialog.placeholder}
                          maxLength={dialog.maxLength}
                          onChange={(event) =>
                            setDialog((current) =>
                              current ? { ...current, value: event.target.value } : current,
                            )
                          }
                          onKeyDown={(event) => {
                            if (event.key === 'Enter') {
                              event.preventDefault();
                              submit();
                            }
                          }}
                        />
                      )}
                    </div>
                  )}
                </div>
              </div>

              <div {...stylex.props(styles.actions)}>
                {dialog.kind !== 'alert' && (
                  <Button variant="secondary" onClick={cancel}>
                    {dialog.cancelLabel}
                  </Button>
                )}
                <Button variant={danger ? 'danger' : 'primary'} onClick={submit}>
                  {dialog.confirmLabel}
                </Button>
              </div>
            </div>
          </div>
        </Portal>
      )}
    </DialogContext.Provider>
  );
}

export function useDialog() {
  const context = useContext(DialogContext);
  if (!context) throw new Error('useDialog phải dùng bên trong DialogProvider');
  return context;
}
