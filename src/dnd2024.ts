export type Ability =
  | 'strength'
  | 'dexterity'
  | 'constitution'
  | 'intelligence'
  | 'wisdom'
  | 'charisma'

export type Skill =
  | 'athletics'
  | 'acrobatics'
  | 'sleightOfHand'
  | 'stealth'
  | 'arcana'
  | 'history'
  | 'investigation'
  | 'nature'
  | 'religion'
  | 'animalHandling'
  | 'insight'
  | 'medicine'
  | 'perception'
  | 'survival'
  | 'intimidation'
  | 'persuasion'
  | 'performance'
  | 'deception'

type Training = 'none' | 'half' | 'proficient' | 'expertise'
type Check = {
  training: Training | null
  adjustment: number | null
  explicitBonus: number | null
}

export type Dnd2024Profile = {
  identity?: {
    player: string
    species: string
    heritage: string
    background: string
    alignment: string
    size: string
    age: string
    appearance: string
    personality: string
    motivations: string
    relations: string
    story: string
    experience: number | null
    classes: {
      name: string
      subclass: string | null
      level: number
      hitDie: number | null
      hitDiceUsed: number | null
    }[]
  } | null
  creature?: {
    category: string
    challenge: string
    hpFormula: string
    movementNotes?: string
    experience: number | null
    tactics: string
    treasure: string
    habitat: string
  } | null
  vitality?: {
    tempHp: number | null
    deathSuccesses: number | null
    deathFailures: number | null
    heroicInspiration: boolean | null
    exhaustion: number | null
  } | null
  money?: Record<
    'copper' | 'silver' | 'electrum' | 'gold' | 'platinum',
    number
  > | null
  inventory?: {
    name: string
    category: string
    quantity: number
    weightKg: number | null
    price: string | null
    equipped: boolean
    attuned: boolean
    description: string
    source?: string | null
    sourceEntryId?: string | null
    rarity?: string | null
    properties?: string | null
    mastery?: string | null
    attunement?: string | null
    damage?: string | null
    armorClass?: string | null
  }[]
  spells?: {
    name: string
    level: number | null
    school: string
    castingTime: string
    range: string
    components: string
    duration: string
    concentration: boolean
    ritual: boolean
    state: string
    description: string
    source: string | null
    sourceEntryId?: string | null
    classes?: string | null
    savingThrows?: string | null
    effectTypes?: string | null
    scaling?: string | null
  }[]
  slots?: {
    kind: 'standard' | 'pact'
    level: number
    maximum: number
    used: number
  }[]

  abilities: Partial<Record<Ability, number>>
  skills: Partial<Record<Skill, Check>>
  saves: Partial<Record<Ability, Check>>
  proficiencies: string[]
  movementM: Partial<Record<'fly' | 'swim' | 'climb' | 'burrow', number>>
  attacks: {
    name: string
    ability: Ability | null
    explicitBonus: number | null
    damage: string | null
  }[]
  features: {
    name: string
    description: string
    category?: string | null
    resource: string | null
  }[]
  resources: {
    name: string
    maximum: number | null
    remaining?: number | null
    recovery: string | null
  }[]
  casting: {
    name: string
    ability: Ability | null
    saveDc: number | null
    attackBonus: number | null
  }[]
  resistances: string[]
  vulnerabilities: string[]
  immunities: string[]
  conditionImmunities: string[]
  senses: string[]
  languages: string[]
  armorMethod: string | null
  initiativeOverride: number | null
  proficiencyOverride: number | null
}

export type SheetProfile = {
  profile: Dnd2024Profile
  derived: {
    modifiers: Partial<Record<Ability, number>>
    proficiency: number | null
    initiative?: number
    passivePerception?: number
    moneyCopper?: number
    inventoryWeightKg?: number
    totalLevel?: number
    casting?: {
      name: string
      saveDc: number | null
      attackBonus: number | null
    }[]
  }
}

export const abilityLabels = {
  strength: 'Force',
  dexterity: 'Dextérité',
  constitution: 'Constitution',
  intelligence: 'Intelligence',
  wisdom: 'Sagesse',
  charisma: 'Charisme',
} satisfies Record<Ability, string>

export const skillLabels: Record<Skill, [string, Ability]> = {
  athletics: ['Athlétisme', 'strength'],
  acrobatics: ['Acrobaties', 'dexterity'],
  sleightOfHand: ['Escamotage', 'dexterity'],
  stealth: ['Discrétion', 'dexterity'],
  arcana: ['Arcanes', 'intelligence'],
  history: ['Histoire', 'intelligence'],
  investigation: ['Investigation', 'intelligence'],
  nature: ['Nature', 'intelligence'],
  religion: ['Religion', 'intelligence'],
  animalHandling: ['Dressage', 'wisdom'],
  insight: ['Intuition', 'wisdom'],
  medicine: ['Médecine', 'wisdom'],
  perception: ['Perception', 'wisdom'],
  survival: ['Survie', 'wisdom'],
  intimidation: ['Intimidation', 'charisma'],
  persuasion: ['Persuasion', 'charisma'],
  performance: ['Représentation', 'charisma'],
  deception: ['Tromperie', 'charisma'],
}
