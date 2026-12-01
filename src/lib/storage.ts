export function inSessionStorage(work: (storage: Storage) => void) {
  if (typeof sessionStorage === "undefined") return
  try {
    work(sessionStorage)
  } catch (error) {
    if (!(error instanceof DOMException)) throw error
  }
}
