from pathlib import Path
import csv
import json
root = Path(__file__).resolve().parents[1]
base = root / 'docs/backlog'
rows = json.loads((base/'backlog.json').read_text(encoding='utf-8'))
ids = {r['id']: r for r in rows}
assert len(ids)==len(rows)==69
assert list(ids)==[f'DMS-{i:03d}' for i in range(1,70)]
for i,r in enumerate(rows):
    assert r['status']=='TODO' or r['status'] in {'IN PROGRESS','READY FOR REVIEW','DONE','BLOCKED'}
    assert r['priority'] in {'P0','P1','P2'} and r['size'] in {'S','M','L'}
    assert len(set(r['depends_on']))==len(r['depends_on'])
    assert all(d in ids for d in r['depends_on']), r['id']
    assert all(r[k].strip() for k in ['scope','acceptance','tests','references','title'])
    for folder in ['tickets','prompts']:
        p=base/folder/(r['id']+'.md')
        assert p.is_file() and r['id'] in p.read_text(encoding='utf-8'), p
    if r['priority']=='P0': assert all(ids[d]['priority']=='P0' for d in r['depends_on']),r['id']
def ancestors(ticket, trail=()):
    assert ticket not in trail, (*trail, ticket)
    direct = set(ids[ticket]['depends_on'])
    return direct.union(*(ancestors(dep, (*trail, ticket)) for dep in direct))

for ticket in ids:
    ancestors(ticket)
original = {f'DMS-{i:03d}' for i in range(1,51)}
assert {r['id'] for r in rows if r['priority']=='P0'} - {'DMS-030'} <= ancestors('DMS-030')
assert original-{'DMS-048','DMS-049','DMS-050'} <= ancestors('DMS-048')
assert not any(ids[d]['priority']=='P2' for d in ancestors('DMS-048'))
for milestone, gate in [('M7', 'DMS-058'), ('M8', 'DMS-069')]:
    milestone_ids = {row['id'] for row in rows if row['milestone'] == milestone}
    assert gate in milestone_ids
    assert milestone_ids - {gate} <= ancestors(gate)
with (base/'backlog.csv').open(encoding='utf-8-sig', newline='') as stream:
    csv_rows = list(csv.DictReader(stream))
assert len(csv_rows)==len(rows)
for csv_row, row in zip(csv_rows, rows):
    for field in ('id','title','milestone','priority','size','status','references'):
        assert csv_row[field]==row[field], (row['id'],field)
    assert csv_row['depends_on']==', '.join(row['depends_on']), row['id']
for name in ['AGENTS.md','docs/reference/BASELINE.md','docs/design/OBSIDIAN.md','docs/data/0001_initial.sql','docs/data/DMS_DDD_V1.0.md','docs/mockups/DMS_Obsidian_HiFi_v1.html']:
    assert (root/name).is_file(),name
print('PASS: 69 IDs, 69 tickets, 69 prompts, dependencies acyclic and CSV aligned, P0 gate complete, release gate and M7/M8 gates complete, optional P2 excluded, reference files present.')
print('Priorities:', {p:sum(r['priority']==p for r in rows) for p in ['P0','P1','P2']})
print('Milestones:', {m:sum(r['milestone']==m for r in rows) for m in ['M0','M1','M2','M3','M4','M5','M6','OPTION','M7','M8']})
