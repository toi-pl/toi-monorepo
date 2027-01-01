
export const apiGet = async <T>(endpoint: string): Promise<T> => {
  const response = await fetch(`/api${endpoint}`);
  
  if (!response.ok) {
    throw new Error(`API error: ${response.status}`);
  }
  
  return response.json() as Promise<T>;
};
