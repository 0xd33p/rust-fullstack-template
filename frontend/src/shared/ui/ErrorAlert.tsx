import { Alert, AlertDescription, AlertTitle } from '@/shared/vendor/shadcn/ui/alert';
import { describeError } from '../api/problem';

export function ErrorAlert({ error }: { error: unknown }) {
  const view = describeError(error);
  return (
    <Alert variant="destructive">
      <AlertTitle>{view.title}</AlertTitle>
      {view.detail ? <AlertDescription>{view.detail}</AlertDescription> : null}
      {view.requestId ? <AlertDescription>Reference: {view.requestId}</AlertDescription> : null}
    </Alert>
  );
}
