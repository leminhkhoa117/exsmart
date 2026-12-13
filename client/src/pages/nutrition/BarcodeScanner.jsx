import { useEffect, useRef, useState } from 'react';
import { Alert, Icon, Modal, Spinner } from '../../components/ui.jsx';
import { normalizeGtin, validateGtin } from './barcode.js';

const NATIVE_FORMATS = ['ean_13', 'ean_8', 'upc_a', 'upc_e', 'code_128'];
const SCAN_CONSTRAINTS = {
  video: { facingMode: { ideal: 'environment' } },
  audio: false,
};

/**
 * Màn hình quét mã vạch bằng camera cho chế độ "Quét mã vạch" ở NutritionPage.
 *
 * Engine theo thứ tự: BarcodeDetector gốc của trình duyệt (Chrome/Edge) →
 * @zxing/browser tải lười (Safari và nơi không có BarcodeDetector).
 * Mọi engine đều dừng track/controls khi đóng để không rò camera.
 * Luôn có lối nhập mã bằng tay cho desktop và khi bị từ chối quyền camera.
 */
export default function BarcodeScanner({ onClose, onDetected }) {
  const videoRef = useRef(null);
  const streamRef = useRef(null);
  const controlsRef = useRef(null);
  const rafRef = useRef(null);
  const detectedRef = useRef(false);
  const onDetectedRef = useRef(onDetected);
  onDetectedRef.current = onDetected;

  const [status, setStatus] = useState('starting'); // starting | scanning | error
  const [errorKind, setErrorKind] = useState(null); // permission | unsupported | generic
  const [torchSupported, setTorchSupported] = useState(false);
  const [torchOn, setTorchOn] = useState(false);
  const [manualCode, setManualCode] = useState('');
  const [manualError, setManualError] = useState('');

  useEffect(() => {
    let cancelled = false;

    const stopAll = () => {
      if (rafRef.current) cancelAnimationFrame(rafRef.current);
      rafRef.current = null;
      try {
        controlsRef.current?.stop?.();
      } catch {
        /* camera đã dừng */
      }
      controlsRef.current = null;
      streamRef.current?.getTracks?.().forEach((track) => track.stop());
      streamRef.current = null;
    };

    const finish = (raw) => {
      clearTimeout(startupTimer);
      if (detectedRef.current || cancelled) return;
      detectedRef.current = true;
      stopAll();
      onDetectedRef.current?.(normalizeGtin(raw));
    };

    const fail = (kind) => {
      if (cancelled) return;
      setErrorKind(kind);
      setStatus('error');
    };

    // Một số trình duyệt treo ở lời nhắc quyền camera; quá 15s không vào được
    // chế độ quét thì coi như lỗi để hiện lối nhập tay thay vì kẹt "Đang mở…".
    let started = false;
    const startupTimer = setTimeout(() => {
      if (!cancelled && !started) {
        stopAll();
        fail('generic');
      }
    }, 15000);

    const startNative = async () => {
      const detector = new window.BarcodeDetector({ formats: NATIVE_FORMATS });
      const stream = await navigator.mediaDevices.getUserMedia(SCAN_CONSTRAINTS);
      if (cancelled) {
        stream.getTracks().forEach((t) => t.stop());
        return true;
      }
      streamRef.current = stream;
      const video = videoRef.current;
      video.srcObject = stream;
      await video.play();
      const track = stream.getVideoTracks()[0];
      if (track?.getCapabilities?.().torch) setTorchSupported(true);
      started = true;
      clearTimeout(startupTimer);
      setStatus('scanning');
      let lastTry = 0;
      const loop = async (ts) => {
        if (cancelled || detectedRef.current) return;
        if (ts - lastTry > 120) {
          lastTry = ts;
          try {
            const codes = await detector.detect(video);
            if (codes?.[0]?.rawValue) {
              finish(codes[0].rawValue);
              return;
            }
          } catch {
            /* khung hình chưa rõ — quét tiếp */
          }
        }
        rafRef.current = requestAnimationFrame(loop);
      };
      rafRef.current = requestAnimationFrame(loop);
      return true;
    };

    const startZxing = async () => {
      const { BrowserMultiFormatOneDReader } = await import('@zxing/browser');
      const reader = new BrowserMultiFormatOneDReader();
      const controls = await reader.decodeFromConstraints(
        SCAN_CONSTRAINTS,
        videoRef.current,
        (result) => {
          if (result) finish(result.getText());
        },
      );
      if (cancelled) {
        controls?.stop?.();
        return true;
      }
      controlsRef.current = controls;
      if (typeof controls?.switchTorch === 'function') setTorchSupported(true);
      started = true;
      clearTimeout(startupTimer);
      setStatus('scanning');
      return true;
    };

    (async () => {
      if (!navigator.mediaDevices?.getUserMedia) {
        fail('unsupported');
        return;
      }
      // BarcodeDetector gốc nhanh và nhẹ; không có hoặc constructor từ chối
      // format thì rơi xuống ZXing. Lỗi quyền camera thì dừng luôn để báo rõ.
      if ('BarcodeDetector' in window) {
        try {
          await startNative();
          return;
        } catch (error) {
          if (cancelled) return;
          if (error?.name === 'NotAllowedError') {
            fail('permission');
            return;
          }
          stopAll();
        }
      }
      try {
        await startZxing();
      } catch (error) {
        if (cancelled) return;
        fail(error?.name === 'NotAllowedError' ? 'permission' : 'generic');
      }
    })();

    return () => {
      cancelled = true;
      clearTimeout(startupTimer);
      stopAll();
    };
  }, []);

  const toggleTorch = async () => {
    const next = !torchOn;
    try {
      const track = streamRef.current?.getVideoTracks?.()[0];
      if (track) {
        await track.applyConstraints({ advanced: [{ torch: next }] });
      } else if (controlsRef.current?.switchTorch) {
        await controlsRef.current.switchTorch(next);
      } else {
        return;
      }
      setTorchOn(next);
    } catch {
      setTorchSupported(false);
      setTorchOn(false);
    }
  };

  const submitManual = (event) => {
    event.preventDefault();
    const { ok, code, message } = validateGtin(manualCode);
    if (!ok) {
      setManualError(message);
      return;
    }
    setManualError('');
    if (!detectedRef.current) {
      detectedRef.current = true;
      onDetectedRef.current?.(code);
    }
  };

  return (
    <Modal label="Quét mã vạch" onClose={onClose} className="sm:max-w-lg">
      <div className="flex items-start justify-between gap-3">
        <div>
          <h2 className="font-display text-[20px] font-semibold text-slate-900 dark:text-white">
            Quét mã vạch
          </h2>
          <p className="mt-1 text-xs text-slate-500 dark:text-slate-400">
            Đưa mã vạch trên bao bì vào khung hình, giữ yên và đủ sáng. Quét trúng sẽ tự tra cứu.
          </p>
        </div>
        <button type="button" className="btn-ghost !p-2" onClick={onClose} aria-label="Đóng">
          <Icon name="close" className="h-4 w-4" />
        </button>
      </div>

      <div className="relative mt-4 aspect-[4/3] overflow-hidden rounded-lg bg-black">
        {status !== 'error' && (
          <>
            <video
              ref={videoRef}
              className="h-full w-full object-cover"
              muted
              playsInline
              autoPlay
            />
            <div className="pointer-events-none absolute inset-x-6 top-1/2 h-16 -translate-y-1/2 rounded-md border-2 border-white/80" />
          </>
        )}
        {status === 'starting' && (
          <div className="absolute inset-0 grid place-items-center text-white">
            <span className="flex items-center gap-2 text-sm">
              <Spinner className="h-4 w-4" /> Đang mở camera…
            </span>
          </div>
        )}
      </div>

      {status === 'scanning' && (
        <p className="mt-3 flex items-center gap-2 text-[12px] text-slate-500 dark:text-slate-400" role="status">
          <Spinner className="h-3.5 w-3.5 shrink-0" />
          Đang tìm mã vạch…
          {torchSupported && (
            <button
              type="button"
              className="btn-secondary ml-auto !px-2.5"
              aria-pressed={torchOn}
              onClick={toggleTorch}
            >
              <Icon name="bolt" className="h-3.5 w-3.5" />
              {torchOn ? 'Tắt đèn' : 'Bật đèn'}
            </button>
          )}
        </p>
      )}

      {status === 'error' && (
        <Alert tone="warning" className="mt-4">
          {errorKind === 'permission'
            ? 'Chưa được cấp quyền dùng camera. Hãy cho phép quyền camera trong trình duyệt, hoặc nhập mã vạch bằng tay bên dưới.'
            : errorKind === 'unsupported'
              ? 'Trình duyệt/thiết bị này không mở được camera (cần HTTPS và quyền camera). Nhập mã vạch bằng tay bên dưới.'
              : 'Không mở được camera. Thử lại, hoặc nhập mã vạch bằng tay bên dưới.'}
        </Alert>
      )}

      <form onSubmit={submitManual} className="mt-4 border-t border-line pt-4 dark:border-white/[0.08]">
        <label htmlFor="barcode-manual-code" className="label">
          Hoặc nhập mã vạch bằng tay
        </label>
        <div className="flex gap-2">
          <input
            id="barcode-manual-code"
            className="input num"
            inputMode="numeric"
            autoComplete="off"
            placeholder="VD: 8934673605823"
            value={manualCode}
            maxLength={20}
            onChange={(e) => {
              setManualCode(e.target.value);
              if (manualError) setManualError('');
            }}
            aria-invalid={manualError ? true : undefined}
            aria-describedby={manualError ? 'barcode-manual-error' : undefined}
          />
          <button type="submit" className="btn-primary shrink-0" disabled={!manualCode.trim()}>
            <Icon name="search" className="h-4 w-4" />
            Tra cứu
          </button>
        </div>
        {manualError && (
          <p id="barcode-manual-error" role="alert" className="mt-1.5 text-[11px] font-medium text-vermilion-600 dark:text-vermilion-300">
            {manualError}
          </p>
        )}
      </form>
    </Modal>
  );
}
