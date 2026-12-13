"""Tests de la migration SQLite, sans dépendance Python externe.
Lancer depuis n'importe quel dossier : python validate_schema.py.
Les données fictives restent en mémoire, aucune base utilisateur n'est touchée.
"""
import sqlite3
from pathlib import Path
from uuid import uuid4
DB = sqlite3.connect(':memory:')
DB.execute('PRAGMA foreign_keys=ON')
DB.executescript(Path(__file__).with_name('0001_initial.sql').read_text(encoding='utf-8'))
N=0

def insert(table, **values):
    fields=list(values)
    DB.execute(f"INSERT INTO {table} ({','.join(fields)}) VALUES ({','.join('?' for _ in fields)})", list(values.values()))

def check(name, fn):
    global N
    fn(); N+=1; print(f'PASS {N:02d} {name}')

def rejects(name, fn):
    def run():
        DB.execute('SAVEPOINT negative')
        try:
            fn()
            # deferred FK violations checked at transaction boundary, not nested savepoint
            if DB.execute('PRAGMA foreign_key_check').fetchall():
                raise sqlite3.IntegrityError('deferred foreign key')
        except sqlite3.IntegrityError:
            return
        finally:
            DB.execute('ROLLBACK TO negative'); DB.execute('RELEASE negative')
        raise AssertionError('Invalid data accepted')
    check(name,run)

def equal(actual, expected):
    assert actual==expected,(actual, expected)

def one(sql, args=()): return DB.execute(sql,args).fetchone()[0]

# Stable test aliases are not production UUIDs. UUID format validated by Rust.
t={'created_at_ms':1,'updated_at_ms':1}
insert('asset_files',sha256='a'*64,relative_path='images/a.png',mime_type='image/png',byte_size=1024,width_px=512,height_px=512,created_at_ms=1)
for asset in ['map','sword','letter']:
    insert('assets',id=asset,file_hash='a'*64,name=asset,**t)
for cid in ['A','B']:
    insert('campaigns',id=cid,name=cid,**t)
for sid,cid in [('s1','A'),('s2','A'),('s3','B')]:
    insert('sessions',id=sid,campaign_id=cid,title=sid,**t)
insert('maps',id='m',campaign_id='A',name='Ruines',image_asset_id='map',**t)
insert('scene_templates',id='st',campaign_id='A',name='Ruines',kind='map',map_id='m',**t)
for i in [1,2]:
    insert('session_scenes',id=f'sc{i}',campaign_id='A',session_id='s1',template_id='st',name='Ruines',kind='map',sort_order=i,**t)
    insert('map_instances',id=f'mi{i}',campaign_id='A',session_id='s1',scene_id=f'sc{i}',map_id='m',image_asset_id='map',**t)
insert('session_state',campaign_id='A',session_id='s1',live_scene_id='sc1',updated_at_ms=1)
insert('creature_templates',id='gob',campaign_id='A',name='Gobelin fictif',hp_max=7,**t)
insert('combats',id='c1',campaign_id='A',session_id='s1',scene_id='sc1',name='Rencontre',**t)
for i in range(3):
    insert('combat_participants',id=f'g{i}',campaign_id='A',session_id='s1',combat_id='c1',creature_id='gob',name=f'Gobelin {i}',hp_current=7,hp_max=7,initiative=20-i,sort_order=i,**t)
DB.execute("UPDATE combats SET status='running',active_participant_id='g0' WHERE id='c1'")
DB.execute("UPDATE session_state SET active_combat_id='c1' WHERE session_id='s1'")
DB.execute("UPDATE sessions SET status='running' WHERE id='s1'")
DB.commit()
check('Migration et intégrité initiale',lambda:equal(one('PRAGMA integrity_check'),'ok'))
check('Clés étrangères activées',lambda:equal(one('PRAGMA foreign_keys'),1))
check('Déduplication physique des images',lambda:equal(one('SELECT count(*) FROM asset_files'),1))
rejects('Hash dupliqué',lambda:insert('asset_files',sha256='a'*64,relative_path='x',mime_type='image/png',byte_size=0,created_at_ms=1))
rejects('Carte de campagne A interdite en B',lambda:insert('scene_templates',id='invalid',campaign_id='B',name='Secret',kind='map',map_id='m',**t))
rejects('Scène de session s1 interdite dans état s2',lambda:insert('session_state',campaign_id='A',session_id='s2',live_scene_id='sc1',updated_at_ms=1))
rejects('Deux sessions running',lambda:DB.execute("UPDATE sessions SET status='running' WHERE id='s2'"))
rejects('Deux combats actifs dans la session',lambda:insert('combats',id='c2',campaign_id='A',session_id='s1',name='Deuxième',**t))
rejects('Suppression d’une image référencée',lambda:DB.execute("DELETE FROM assets WHERE id='map'"))
rejects('JSON invalide',lambda:DB.execute("UPDATE maps SET grid_json='not-json' WHERE id='m'"))
rejects('JSON de mauvais type',lambda:DB.execute("UPDATE maps SET grid_json='[]' WHERE id='m'"))
rejects('Position de tour dupliquée',lambda:DB.execute("UPDATE combat_participants SET sort_order=0 WHERE id='g1'"))
DB.execute("UPDATE combat_participants SET hp_current=3 WHERE id='g1'")
check('PV indépendants par instance',lambda:equal(DB.execute('SELECT hp_current FROM combat_participants ORDER BY sort_order').fetchall(),[(7,),(3,),(7,)]))
check('Fiche bestiaire intacte',lambda:equal(one("SELECT hp_max FROM creature_templates WHERE id='gob'"),7))
DB.execute("UPDATE combat_participants SET initiative=-2,hp_current=12 WHERE id='g1'")
check('Initiative négative et PV maison autorisés',lambda:equal(DB.execute("SELECT initiative,hp_current FROM combat_participants WHERE id='g1'").fetchone(),(-2,12)))
# Temporary positive offsets avoid unique conflicts during reordering.
DB.execute("UPDATE combat_participants SET sort_order=sort_order+100 WHERE combat_id='c1'")
for i,g in enumerate(['g1','g2','g0']): DB.execute('UPDATE combat_participants SET sort_order=? WHERE id=?',(i,g))
check('Ordre manuel distinct de l’initiative',lambda:equal(one('SELECT id FROM combat_participants ORDER BY sort_order LIMIT 1'),'g1'))
check('Combattant actif stable au réordonnancement',lambda:equal(one("SELECT active_participant_id FROM combats WHERE id='c1'"),'g0'))
rejects('Combat running sans participant actif',lambda:DB.execute("UPDATE combats SET active_participant_id=NULL WHERE id='c1'"))
insert('combats',id='cs',campaign_id='A',session_id='s1',name='Ancien',status='suspended',**t)
insert('combat_participants',id='other',campaign_id='A',session_id='s1',combat_id='cs',name='Autre',sort_order=0,**t)
rejects('Participant actif appartenant à un autre combat',lambda:DB.execute("UPDATE combats SET active_participant_id='other' WHERE id='c1'"))
insert('fog_operations',id='f1',campaign_id='A',session_id='s1',map_instance_id='mi1',sequence=1,mode='reveal',shape='brush',points_json='[[10,20],[30,40]]',brush_radius=20,created_at_ms=1)
DB.execute("UPDATE map_instances SET fog_cursor=1 WHERE id='mi1'")
check('Brouillards distincts sur même carte',lambda:equal(DB.execute('SELECT fog_cursor FROM map_instances ORDER BY id').fetchall(),[(1,),(0,)]))
rejects('Séquence de brouillard dupliquée',lambda:insert('fog_operations',id='f2',campaign_id='A',session_id='s1',map_instance_id='mi1',sequence=1,mode='hide',shape='all',created_at_ms=1))
rejects('Pinceau sans rayon',lambda:insert('fog_operations',id='f2',campaign_id='A',session_id='s1',map_instance_id='mi1',sequence=2,mode='hide',shape='brush',created_at_ms=1))
insert('reveal_definitions',id='d',campaign_id='A',internal_name='Épée',image_asset_id='sword',private_notes='SECRET',**t)
for i in [1,2]:
    insert('reveal_instances',id=f'r{i}',campaign_id='A',session_id='s1',definition_id='d',source_scene_id='sc1',image_asset_id='sword',x=i/3,y=.5,size_relative=.25,**t)
    insert('reveal_discoveries',id=f'disc{i}',campaign_id='A',session_id='s1',instance_id=f'r{i}',definition_id='d',image_asset_id='sword',scene_id='sc1',created_at_ms=1)
DB.execute("UPDATE reveal_instances SET visibility='removed' WHERE id='r1'")
check('Retrait individuel sans perte d’historique',lambda:equal((one("SELECT count(*) FROM reveal_instances WHERE visibility='visible'"),one('SELECT count(*) FROM reveal_discoveries')),(1,2)))
rejects('Révélation hors repère normalisé',lambda:DB.execute("UPDATE reveal_instances SET x=1.5 WHERE id='r2'"))
rejects('Suppression physique d’une découverte référencée',lambda:DB.execute("DELETE FROM reveal_instances WHERE id='r1'"))
insert('combat_concentrations',id='co',campaign_id='A',session_id='s1',participant_id='g0',spell_name='Bénédiction',**t)
rejects('Deux concentrations simultanées pour un participant',lambda:insert('combat_concentrations',id='co2',campaign_id='A',session_id='s1',participant_id='g0',spell_name='Autre',**t))
DB.commit()
check('Intégrité finale',lambda:equal(one('PRAGMA integrity_check'),'ok'))
check('Aucune FK orpheline',lambda:equal(DB.execute('PRAGMA foreign_key_check').fetchall(),[]))
# Backup API round-trip test.
copy=sqlite3.connect(':memory:'); DB.backup(copy)
check('Instantané SQLite restaurable',lambda:equal(copy.execute('SELECT count(*) FROM reveal_discoveries').fetchone()[0],2))
print(f'\n{N}/{N} tests réussis — SQLite {sqlite3.sqlite_version}')
