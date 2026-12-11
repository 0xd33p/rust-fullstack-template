import type { FieldPath, FieldValues, UseFormSetError } from 'react-hook-form';
import { describeError } from '../api/problem';

export function applyFieldErrors<T extends FieldValues>(
  error: unknown,
  knownFields: readonly FieldPath<T>[],
  setError: UseFormSetError<T>,
): string[] {
  const unmatched: string[] = [];
  for (const fe of describeError(error).fieldErrors) {
    const match = knownFields.find((f) => f === fe.field);
    if (match) setError(match, { type: 'server', message: fe.message });
    else unmatched.push(`${fe.field}: ${fe.message}`);
  }
  return unmatched;
}
