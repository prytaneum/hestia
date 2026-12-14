export function matchesQuery(query: string, ...values: string[]) {
  const needle = query.trim().toLowerCase();
  return (
    !needle || values.some((value) => value.toLowerCase().includes(needle))
  );
}
