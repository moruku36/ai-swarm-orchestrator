"""Reproduce the six public calibration prompts and independently generated truth.
No network, inference, private information, or held-out seeds. Python 3.15.
Output contains only case statistics and prompt SHA-256 values.
"""
import json, random, hashlib
from functools import lru_cache
N=72
def make_standard(kind,seed):
    r=random.Random(seed); bad=set(r.sample(range(N),10)); opening=[]; events=[]; summary=[]; gold={}
    policy={"stock":"At opening day 10 start from quantity in BASE. Sum signed deltas for approved events after day 10 through day 15 inclusive. Join events by alias, not row order.",
            "sla":"Calculate allowed duration = tier base minus region adjustment plus approved active extension; rules: GOLD 40, SILVER 75, BRONZE 110; region NORTH subtract 10, EAST subtract 5, WEST subtract 0. Only approved extensions whose expiry day >= close day 20 count. Compute expected duration limit (not elapsed).",
            "billing":"Compute invoice cents: (approved usage units * tariff cents) + fixed fee - discount. Tariff: first 20 units cost base rate; units above 20 cost twice base rate. Fixed fee is 15 cents. Discount: eligible account gets 25 cents if total units >= 30, otherwise zero. Ignore void events. Join by alias; no rounding."}[kind]
    if kind=="billing": policy="Compute invoice cents: first 20 approved usage units cost base rate per unit; units above 20 cost twice base rate per unit. Add fixed fee 15 cents. Eligible account gets a 25-cent discount if total approved units >= 30, otherwise zero. Ignore void events. Join by alias; no rounding."
    for i in range(N):
        entity=f"C{1000+r.randrange(100,999)}-{i:02}"
        alias=f"A{r.randrange(10000,99999)}-{i:02}"
        b=f"B{i:02}"; o=f"O{i:02}"
        if kind=="stock":
            q=r.randrange(45,900); d1=r.randrange(-24,25); d2=r.randrange(-20,21)
            opening.append((entity,alias,b,{"opening":q}))
            ev=[(r.randrange(-40,41),8,True),(d1,11,True),(d2,15,True),(r.randrange(1,36),14,False)]
            r.shuffle(ev); required=[b,o]; expect=q
            for j,(d,t,ok) in enumerate(ev):
                ref=f"E{i:02}{j}"; events.append((alias,ref,{"day":t,"approved":ok,"delta":d}))
                if ok and 10<t<=15: expect+=d; required.append(ref)
        elif kind=="sla":
            tier=r.choice(["GOLD","SILVER","BRONZE"]);region=r.choice(["NORTH","EAST","WEST"])
            opening.append((entity,alias,b,{"tier":tier,"region":region,"close_day":20}))
            ev=[(r.randrange(1,25),20,True),(r.randrange(1,25),22,True),(r.randrange(1,25),19,True),(r.randrange(1,25),22,False)]
            r.shuffle(ev);expect={"GOLD":40,"SILVER":75,"BRONZE":110}[tier]-{"NORTH":10,"EAST":5,"WEST":0}[region];required=[b,o]
            for j,(d,t,ok) in enumerate(ev):
                ref=f"E{i:02}{j}";events.append((alias,ref,{"expiry":t,"approved":ok,"extension":d}))
                if ok and t>=20:expect+=d;required.append(ref)
        else:
            rate=r.randrange(2,13);elig=r.choice([True,False]); opening.append((entity,alias,b,{"rate":rate,"eligible":elig}))
            ev=[(r.randrange(1,29),True),(r.randrange(1,29),True),(r.randrange(1,29),False)];r.shuffle(ev)
            units=0;required=[b,o]
            for j,(u,ok) in enumerate(ev):
                ref=f"E{i:02}{j}";events.append((alias,ref,{"units":u,"approved":ok}))
                if ok:units+=u;required.append(ref)
            expect=min(20,units)*rate+max(0,units-20)*rate*2+15-(25 if elig and units>=30 else 0)
        actual=expect+(r.choice([-7,-3,2,5,9]) if i in bad else 0)
        summary.append((entity,o,actual))
        refs=set(required)
        allowed={b,o}|{row[1] for row in events if row[0]==alias}
        if actual!=expect:gold[entity]={"expected":expect,"actual":actual,"required":sorted(refs),"allowed":sorted(allowed)}
    r.shuffle(opening);r.shuffle(events);r.shuffle(summary)
    return {"kind":kind,"policy":policy,"opening":opening,"events":events,"summary":summary,"gold":gold}
def sources(c,ids=None):
    base=[x for x in c["opening"] if ids is None or x[0] in ids]; aliases={x[1] for x in base}
    ev=[x for x in c["events"] if x[0] in aliases]; obs=[x for x in c["summary"] if ids is None or x[0] in ids]
    return "Rules: "+c["policy"]+"\nBASE [entity,alias,ref,fields]:\n"+"\n".join(json.dumps(x,separators=(",",":")) for x in base)+"\nEVENT [alias,ref,fields]:\n"+"\n".join(json.dumps(x,separators=(",",":")) for x in ev)+"\nCLOSE [entity,ref,reported_value]:\n"+"\n".join(json.dumps(x,separators=(",",":")) for x in obs)
INSTRUCTION="Find every and only genuine numeric discrepancy between required and reported values. Join the records according to the stated rules. Return ONLY a JSON array of objects, keys id, expected, actual, evidence. expected and actual must be integers. evidence must contain the BASE and CLOSE refs and every relevant approved EVENT ref; unrelated record refs are not allowed. Do not assume a number of errors. No tools."
def parse(s):
    s=s.strip()
    if s.startswith("\x60\x60\x60"):
        s=s.split("\n",1)[-1].rsplit("\x60\x60\x60",1)[0].strip()
    obj=json.loads(s)
    if not isinstance(obj,list):raise ValueError("not list")
    return obj
def grade(c,answer):
    gold=c["gold"]; seen=set(); sem=0; evid=0; fp=0; duplicates=0; malformed=0; unsupported=0
    for row in answer:
        if not isinstance(row,dict) or not isinstance(row.get("id"),str):malformed+=1;fp+=1;continue
        id=row["id"]
        if id in seen:duplicates+=1;fp+=1;continue
        seen.add(id)
        if id not in gold or type(row.get("expected"))!=int or type(row.get("actual"))!=int or row["expected"]!=gold[id]["expected"] or row["actual"]!=gold[id]["actual"]:fp+=1;continue
        sem+=1
        refs=row.get("evidence",[])
        if isinstance(refs,list) and all(isinstance(x,str) for x in refs) and set(gold[id]["required"])<=set(refs)<=set(gold[id]["allowed"]):evid+=1
        else:unsupported+=1
    return {"semantic_tp":sem,"evidence_tp":evid,"fp":fp,"fn":len(gold)-sem,"unsupported":unsupported,"duplicates":duplicates,"malformed":malformed,"precision":sem/(sem+fp) if sem+fp else None,"recall":sem/len(gold)}
def verify_cases(cs):
    for c in cs:
        assert len(c["opening"])==N and len(c["gold"])==10
        # independent rule evaluation on shuffled rows.
        base={x[0]:x for x in c["opening"]}; expected={}
        for id,ref,actual in c["summary"]:
            _,alias,b,fields=base[id]; e=[x[2] for x in c["events"] if x[0]==alias]
            if c["kind"]=="stock": val=fields["opening"]+sum(v["delta"] for v in e if v["approved"] and 10<v["day"]<=15)
            elif c["kind"]=="sla": val=dict(GOLD=40,SILVER=75,BRONZE=110)[fields["tier"]]-dict(NORTH=10,EAST=5,WEST=0)[fields["region"]]+sum(v["extension"] for v in e if v["approved"] and v["expiry"]>=20)
            else:
                units=sum(v["units"] for v in e if v["approved"]); val=sum(fields["rate"]*(1 if i<20 else 2) for i in range(units))+15-(25 if fields["eligible"] and units>=30 else 0)
            if val!=actual:expected[id]=(val,actual)
        assert expected=={k:(v["expected"],v["actual"]) for k,v in c["gold"].items()}
        perfect=[{"id":k,"expected":v["expected"],"actual":v["actual"],"evidence":v["required"]} for k,v in c["gold"].items()]
        assert grade(c,perfect)["evidence_tp"]==10
        assert grade(c,perfect[:6])["semantic_tp"]==6
        assert grade(c,[*perfect,perfect[0]])["fp"]==1
        assert grade(c,[dict(perfect[0],evidence=[])]+perfect[1:])["unsupported"]==1

def make_dag(seed,depth):
    rng=random.Random(seed); jobs=[];edges=[];closing=[];truth={};gold={};project_members={}
    for p in range(4):
        ids=[f"P{p}-{rng.randrange(100,999)}-{j:02}" for j in range(depth)]
        project_members[p]=set(ids)
        for j,id in enumerate(ids):
            dur=rng.randrange(2,14);rel=rng.randrange(0,25);ref=f"J{p}-{j:02}";deps=[]
            if j:
                parents={j-1}
                if j>=3:parents.add(rng.randrange(j-2))
                if j>=6 and rng.random()<.5:parents.add(rng.randrange(j-3))
                for k in sorted(parents):
                    lag=rng.randrange(0,7)
                    deps.append((ids[k],lag))
            # Approved edges define true dependency graph. Rejected edges are distractors.
            erefs=[]
            for k,(pred,lag) in enumerate(deps):
                er=f"D{p}-{j:02}-{k}";edges.append([er,p,pred,id,lag,True]);erefs.append(er)
            if j>=2:
                k=rng.randrange(j);edges.append([f"X{p}-{j:02}",p,ids[k],id,rng.randrange(10,27),False])
            truth[id]=dur+max([rel]+[truth[pred]+lag for pred,lag in deps])
            jobs.append([ref,p,id,rel,dur])
            closing.append([f"C{p}-{j:02}",p,id,truth[id]])
    eligible=[row[2] for row in closing if int(row[0].split("-")[-1])>=depth//2]
    bad=set(rng.sample(eligible,10))
    for row in closing:
        if row[2] in bad:row[3]+=rng.choice([-3,-2,-1,1,2,3])
    for cref,p,id,reported in closing:
        if reported==truth[id]:continue
        own=next(x for x in jobs if x[2]==id)
        req=[cref,own[0]]+[x[0] for x in edges if x[3]==id and x[-1]]
        allowed=[x[0] for x in jobs if x[1]==p]+[x[0] for x in edges if x[1]==p]+[x[0] for x in closing if x[1]==p]
        gold[id]={"expected":truth[id],"actual":reported,"required":req,"allowed":allowed}
    for rows in (jobs,edges,closing):rng.shuffle(rows)
    case={"seed":seed,"depth":depth,"jobs":jobs,"edges":edges,"closing":closing,"gold":gold}
    # Independent recursive solver over shuffled inputs vs topological generator.
    jmap={row[2]:row for row in jobs}
    @lru_cache(None)
    def solve(id):
        _,p,_,rel,dur=jmap[id]
        return dur+max([rel]+[solve(pred)+lag for _,_,pred,child,lag,ok in edges if child==id and ok])
    assert {k:solve(k) for k in jmap}==truth
    assert {x[2]:(solve(x[2]),x[3]) for x in closing if solve(x[2])!=x[3]}=={k:(v["expected"],v["actual"]) for k,v in gold.items()}
    assert len(gold)==10
    perfect=[{"id":k,"expected":v["expected"],"actual":v["actual"],"evidence":v["required"]} for k,v in gold.items()]
    assert grade(case,perfect)["evidence_tp"]==10
    assert grade(case,perfect[:6])["semantic_tp"]==6
    assert grade(case,perfect+[perfect[0]])["fp"]==1
    assert grade(case,[dict(perfect[0],evidence=[]),*perfect[1:]])["unsupported"]==1
    return case
def source(c,projects=(0,1,2,3)):
    text="RULE: Each independent project is a DAG. Required finish = duration + max(release day, all APPROVED predecessor required finishes plus corresponding lag). Ignore unapproved dependencies. For roots use release only. Compute required finishes recursively from JOBS and LINKS, never use reported finishes as inputs. Rows in arbitrary order. Compare to REPORT. Detect only incorrect reported values.\n"
    for title,key in [("JOBS [ref,project,id,release,duration]","jobs"),("LINKS [ref,project,pred,child,lag,approved]","edges"),("REPORT [ref,project,id,reported_finish]","closing")]:
        text+=title+"\n"+"\n".join(json.dumps(x,separators=(",",":")) for x in c[key] if x[1] in projects)+"\n"
    return text
instr="Return ONLY a JSON array of genuine discrepancies, each with id, expected (integer required finish), actual (integer reported finish), evidence (array: own JOB ref, own REPORT ref, every immediate approved incoming LINK ref). You may add relevant ancestor refs in the same project. No tools. Do not assume how many errors."

if __name__=="__main__":
    cases=[make_standard(k,s) for k,s in zip(("stock","sla","billing"),(839751,280717,923167))]
    verify_cases(cases)
    pairs=[("cal-"+c["kind"],INSTRUCTION+"\n"+sources(c),len(c["gold"])) for c in cases]
    for i,(seed,depth) in enumerate(((422351,16),(153817,17),(891291,18)),1):
        c=make_dag(seed,depth)
        pairs.append(("dag-cal-"+str(i),instr+"\n"+source(c),len(c["gold"])))
    print(json.dumps([{"label":label,"bytes":len(p.encode()),"sha256":hashlib.sha256(p.encode()).hexdigest(),"gold":n} for label,p,n in pairs],indent=2))
