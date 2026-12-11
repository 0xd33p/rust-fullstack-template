import { describe, expect, it } from 'vitest';
import { ApiError, describeError, NetworkError, parseProblem } from './problem';

describe('parseProblem', () => {
  it('accepts a backend problem document', () => {
    const problem = parseProblem(
      {
        type: 'urn:problem:task.not_found',
        title: 'Not found',
        status: 404,
        code: 'task.not_found',
        request_id: 'req-1',
      },
      404,
    );
    expect(problem.code).toBe('task.not_found');
    expect(problem.errors).toEqual([]);
  });

  it('turns an unrecognised body into an explicit client error instead of hiding it', () => {
    const problem = parseProblem('<html>502 Bad Gateway</html>', 502);
    expect(problem.code).toBe('client.unexpected_response');
    expect(problem.status).toBe(502);
  });
});

describe('describeError', () => {
  it('exposes the request id so users can quote it to support', () => {
    const error = new ApiError(
      parseProblem(
        {
          type: 't',
          title: 'Internal server error',
          status: 500,
          code: 'internal',
          request_id: 'abc',
        },
        500,
      ),
    );
    expect(describeError(error).requestId).toBe('abc');
  });

  it('distinguishes network failure from unknown bugs', () => {
    expect(describeError(new NetworkError(new TypeError('fetch failed'))).title).toBe(
      'Cannot reach the server',
    );
    expect(describeError(new Error('boom')).title).toBe('Something went wrong');
  });
});
