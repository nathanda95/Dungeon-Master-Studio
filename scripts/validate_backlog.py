from pathlib import Path
import json, sys
root = Path(__file__).resolve().parents[1]
base = root / 'docs/backlog'
rows = json.loads((base/'backlog.json').read_text(encoding='utf-8'))
ids = {r['id']: r for r in rows}
assert len(ids)==len(rows)==50
assert list(ids)==[f'DMS-{i:03d}' for i in range(1,51)]
for i,r in enumerate(rows):
    assert r['status']=='TODO' or r['status'] in {'IN PROGRESS','READY FOR REVIEW','DONE','BLOCKED'}
    assert r['priority'] in {'P0','P1','P2'} and r['size'] in {'S','M','L'}
    assert len(set(r['depends_on']))==len(r['depends_on'])
    assert all(d in ids and int(d[-3:]) < int(r['id'][-3:]) for d in r['depends_on']), r['id']
    assert all(r[k].strip() for k in ['scope','acceptance','tests','references','title'])
    for folder in ['tickets','prompts']:
        p=base/folder/(r['id']+'.md')
        assert p.is_file() and r['id'] in p.read_text(encoding='utf-8'), p
    if r['priority']=='P0': assert all(ids[d]['priority']=='P0' for d in r['depends_on']),r['id']
def ancestors(id):
    result=set(ids[id]['depends_on'])
    for dep in list(result):result |= ancestors(dep)
    return result
assert {r['id'] for r in rows if r['priority']=='P0'} - {'DMS-030'} <= ancestors('DMS-030')
assert set(ids)-{'DMS-048','DMS-049','DMS-050'} <= ancestors('DMS-048')
assert not any(ids[d]['priority']=='P2' for d in ancestors('DMS-048'))
for name in ['AGENTS.md','docs/reference/BASELINE.md','docs/design/OBSIDIAN.md','docs/data/0001_initial.sql','docs/data/DMS_DDD_V1.0.md','docs/mockups/DMS_Obsidian_HiFi_v1.html']:
    assert (root/name).is_file(),name
print('PASS: 50 IDs, 50 tickets, 50 prompts, dependencies topological, P0 gate complete, release gate complete, optional P2 excluded, reference files present.')
print('Priorities:', {p:sum(r['priority']==p for r in rows) for p in ['P0','P1','P2']})
print('Milestones:', {m:sum(r['milestone']==m for r in rows) for m in ['M0','M1','M2','M3','M4','M5','M6','OPTION']})
