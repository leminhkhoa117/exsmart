import { useState } from 'react';
import { Link } from 'react-router-dom';
import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import * as stylex from '@stylexjs/stylex';
import { sketch } from '../styles/tokens.stylex.js';
import AuthShell from '../components/AuthShell.jsx';
import { Alert, Button, Field, Spinner } from '../components/ui.jsx';
import { forgotPasswordSchema } from '../lib/schemas.js';
import { forgotPasswordRequest } from '../api/auth.js';
import { getErrorMessage } from '../api/client.js';

const INPUT_CLASS =
  'input focus-visible:outline focus-visible:outline-[3px] focus-visible:outline-offset-2 focus-visible:outline-[#1e1d1b] dark:focus-visible:outline-[#ffd84d]';

const styles = stylex.create({
  stack: { display: 'flex', flexDirection: 'column', gap: 16 },
  form: { display: 'flex', flexDirection: 'column', gap: 16 },
  link: {
    fontWeight: 700,
    color: sketch.ink,
    textDecorationLine: 'underline',
    textDecorationColor: sketch.red,
    textDecorationThickness: 2,
    textUnderlineOffset: 3,
    ':hover': { textDecorationColor: sketch.ink },
  },
  inlineLink: {
    fontWeight: 700,
    textDecorationLine: 'underline',
    textUnderlineOffset: 3,
  },
});

export default function ForgotPassword() {
  const [result, setResult] = useState(null);
  const {
    register,
    handleSubmit,
    formState: { errors, isSubmitting },
    setError,
  } = useForm({ resolver: zodResolver(forgotPasswordSchema) });

  const onSubmit = async (values) => {
    try {
      const data = await forgotPasswordRequest(values);
      setResult(data);
    } catch (error) {
      setError('root', { message: getErrorMessage(error, 'Không gửi được yêu cầu') });
    }
  };

  return (
    <AuthShell
      title="Quên mật khẩu"
      subtitle="Nhập email đã đăng ký. Nếu tài khoản tồn tại, chúng tôi sẽ gửi link đặt lại mật khẩu."
      footer={
        <>
          Nhớ mật khẩu rồi?{' '}
          <Link {...stylex.props(styles.link)} to="/login">
            Đăng nhập
          </Link>
        </>
      }
    >
      {result ? (
        <div {...stylex.props(styles.stack)}>
          <Alert tone="success">
            Nếu email này có tài khoản, link đặt lại mật khẩu đã được gửi. Link hết hạn sau 30 phút.
          </Alert>
          {result.devResetUrl && (
            <Alert tone="info" title="Môi trường phát triển">
              Chưa cấu hình email nên đây là link đặt lại trực tiếp:{' '}
              <a {...stylex.props(styles.inlineLink)} href={result.devResetUrl}>
                mở link đặt lại mật khẩu
              </a>
            </Alert>
          )}
          <Button as={Link} to="/login" variant="secondary" className="w-full">
            Quay lại đăng nhập
          </Button>
        </div>
      ) : (
        <form onSubmit={handleSubmit(onSubmit)} {...stylex.props(styles.form)} noValidate>
          {errors.root?.message && <Alert tone="danger">{errors.root.message}</Alert>}
          <Field label="Email" error={errors.email?.message}>
            <input
              className={INPUT_CLASS}
              type="email"
              autoComplete="email"
              placeholder="ban@email.com"
              {...register('email')}
            />
          </Field>
          <Button type="submit" className="w-full" disabled={isSubmitting}>
            {isSubmitting ? <Spinner className="h-4 w-4" /> : null}
            Gửi link đặt lại
          </Button>
        </form>
      )}
    </AuthShell>
  );
}
