export function get<T extends HTMLElement>(id: string) {
  const element = document.getElementById(id)
  if (!element) throw new Error(`Élément du banc d’essai absent : ${id}`)
  return element as T
}
