// eslint-disable-next-line @typescript-eslint/no-explicit-any
type GenericFunction = (...args: any[]) => any;
type AsyncGenericFunction<T extends GenericFunction> = (
  ...args: Parameters<T>
) => Promise<ReturnType<T>>;

interface AsyncRunner<T extends GenericFunction> {
  loading: () => boolean;
  error: () => string | Error | null;
  run: AsyncGenericFunction<T>;
}

export function runAsync<T extends GenericFunction>(
  asyncFn: AsyncGenericFunction<T>,
): AsyncRunner<T> {
  let loading = $state(false);
  let error: string | Error | null = $state(null);

  const run: AsyncGenericFunction<T> = async (...args) => {
    try {
      loading = true;
      return await asyncFn(...args);
    } catch (e) {
      if (typeof e == "string" || e instanceof Error) {
        error = e;
        return Promise.reject(e);
      } else {
        console.error(e);
        throw new Error("Invalid error type", { cause: e });
      }
    } finally {
      loading = false;
    }
  };

  return {
    loading: () => {
      return loading;
    },
    error: () => {
      return error;
    },
    run,
  };
}
