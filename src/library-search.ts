export const categories = {
  map: 'Carte',
  illustration: 'Illustration',
  portrait: 'Portrait',
  token: 'Jeton',
  music: 'Musique',
  ambience: 'Ambiance',
  environment: 'Environnement',
  effect: 'Effet',
  document: 'Document',
  reveal: 'Révélation',
  other: 'Autre',
}

export function matchesSearch(query: string, fields: string[]) {
  const normalize = (value: string) =>
    value.normalize('NFD').replace(/\p{M}/gu, '').toLocaleLowerCase('fr')
  const content = normalize(fields.join(' '))
  return normalize(query.trim())
    .split(/\s+/)
    .every((word) => content.includes(word))
}
