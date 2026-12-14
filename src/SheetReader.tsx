import { abilityLabels, type Ability, type SheetProfile } from './dnd2024'
import type { Sheet } from './Sheets'

const featureGroups = [
  ['trait', 'Traits'],
  ['action', 'Actions'],
  ['bonus', 'Actions bonus'],
  ['reaction', 'Réactions'],
  ['legendary', 'Actions légendaires'],
  ['recharge', 'Recharges'],
  ['other', 'Autres capacités'],
] as const

const signs = (value?: number | null) =>
  value == null ? '—' : value < 0 ? '−' + Math.abs(value) : '+' + value

function CreatureDetails({ reading }: { reading: SheetProfile }) {
  const { profile, derived } = reading
  const lines = [
    ['Déplacements', profile.creature?.movementNotes],
    ['Sens', profile.senses.join(' · ')],
    ['Langues', profile.languages.join(' · ')],
    ['Résistances', profile.resistances.join(' · ')],
    ['Vulnérabilités', profile.vulnerabilities.join(' · ')],
    ['Immunités', profile.immunities.join(' · ')],
    ['Immunités aux états', profile.conditionImmunities.join(' · ')],
  ]
  return (
    <>
      {Object.keys(profile.abilities).length > 0 && (
        <table className="creature-abilities">
          <caption>Caractéristiques</caption>
          <thead>
            <tr>
              <th scope="col">Caractéristique</th>
              <th scope="col">Valeur</th>
              <th scope="col">
                <abbr title="Modificateur">MOD</abbr>
              </th>
              <th scope="col">
                <abbr title="Jet de sauvegarde">JS</abbr>
              </th>
            </tr>
          </thead>
          <tbody>
            {(Object.keys(abilityLabels) as Ability[]).map((ability) => (
              <tr key={ability}>
                <th scope="row">{abilityLabels[ability]}</th>
                <td>{profile.abilities[ability] ?? '—'}</td>
                <td>{signs(derived.modifiers[ability])}</td>
                <td>{signs(profile.saves[ability]?.explicitBonus)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
      {lines.some(([, value]) => value) && (
        <dl className="creature-details">
          {lines.map(
            ([label, value]) =>
              value && (
                <div key={label}>
                  <dt>{label}</dt>
                  <dd>{value}</dd>
                </div>
              ),
          )}
        </dl>
      )}
      {featureGroups.map(([category, label]) => {
        const features = profile.features.filter((feature) =>
          category === 'other'
            ? !featureGroups.some(
                ([key]) => key !== 'other' && key === feature.category,
              )
            : feature.category === category,
        )
        return (
          features.length > 0 && (
            <details
              className="sheet-reading-block"
              key={category}
              open={category === 'action' || undefined}
            >
              <summary>{label}</summary>
              {features.map((feature, index) => (
                <div className="creature-feature" key={index}>
                  <strong>{feature.name}</strong>
                  <p>{feature.description}</p>
                </div>
              ))}
            </details>
          )
        )
      })}
    </>
  )
}

export function SheetSummary({
  sheet,
  reading,
  live,
}: {
  sheet: Partial<Sheet>
  reading?: SheetProfile | null
  live?: { initiative: number | null; temporaryHp: number }
}) {
  return (
    <div className="sheet-reader">
      <dl className="sheet-summary">
        <dt>CA</dt>
        <dd>{sheet.armorClass ?? '—'}</dd>
        <dt>PV</dt>
        <dd>
          {live || sheet.hpCurrent != null
            ? (sheet.hpCurrent ?? '—') + ' / '
            : ''}
          {sheet.hpMax ?? '—'}
          {!!live?.temporaryHp && <> (+{live.temporaryHp} temp.)</>}
        </dd>
        <dt>Vitesse</dt>
        <dd>{sheet.speedM == null ? '—' : sheet.speedM + ' m'}</dd>
        {sheet.level != null && (
          <>
            <dt>Niveau</dt>
            <dd>{sheet.level}</dd>
          </>
        )}
        {live && (
          <>
            <dt>Initiative du combat</dt>
            <dd>{live.initiative ?? '—'}</dd>
          </>
        )}
        {reading?.derived.initiative != null && (
          <>
            <dt>Initiative de référence</dt>
            <dd>{signs(reading.derived.initiative)}</dd>
          </>
        )}
        {reading?.profile.creature?.challenge && (
          <>
            <dt>FP</dt>
            <dd>{reading.profile.creature.challenge}</dd>
          </>
        )}
      </dl>
      {reading && <CreatureDetails reading={reading} />}
      {sheet.traits && (
        <div className="sheet-reading-block">
          <strong>Traits</strong>
          <p>{sheet.traits}</p>
        </div>
      )}
      {sheet.actions && (
        <div className="sheet-reading-block">
          <strong>Actions</strong>
          <p>{sheet.actions}</p>
        </div>
      )}
      {sheet.privateNotes && (
        <div className="sheet-reading-block">
          <strong>Notes privées</strong>
          <p>{sheet.privateNotes}</p>
        </div>
      )}
      {sheet.srdSource && (
        <details className="sheet-reading-block">
          <summary>
            Source SRD 5.2.1 FR · p. {sheet.srdSource.page}
            {sheet.srdSource.pageEnd &&
            sheet.srdSource.pageEnd > sheet.srdSource.page
              ? '–' + sheet.srdSource.pageEnd
              : ''}
          </summary>
          <small>Wizards of the Coast LLC · CC BY 4.0</small>
          {!!sheet.srdSource.statBlockReview?.length && (
            <p>
              Champs à relire · {sheet.srdSource.statBlockReview.join(', ')}
            </p>
          )}
          <p>{sheet.srdSource.text}</p>
        </details>
      )}
    </div>
  )
}
