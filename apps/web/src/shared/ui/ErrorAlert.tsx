import { describeError } from '../api/problem';

export function ErrorAlert({ error }: { error: unknown }) {
  const view = describeError(error);
  return (
    <div role="alert" className="alert">
      <strong>{view.title}</strong>
      {view.detail ? <p>{view.detail}</p> : null}
      {view.requestId ? <small>Reference: {view.requestId}</small> : null}
    </div>
  );
}
