"""Régénère src-tauri/data/models.json et catalog.json à partir de Hugging Face et d'Ollama.

Les tailles de fichiers viennent de l'API Hugging Face ; les notes de qualité sont éditoriales
(voir README, section Méthode). Usage : python tools/build_catalog.py
"""
import html, json, re, sys, urllib.parse, urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "src-tauri" / "data"
HF = "https://huggingface.co"

def fetch(url):
    req = urllib.request.Request(url, headers={"User-Agent": "diapason-catalog"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read().decode("utf-8")

def api(path):
    return json.loads(fetch(HF + "/api/" + path))

# id, nom, éditeur, dépôt officiel, dépôt GGUF, tag ollama, milliards de paramètres, part active (1 = dense),
# Go de cache par tranche de 8k jetons, vision, notes [équilibré, chat, code, tâches], résumé
M = [
 ("glm-5.3-flash","GLM 5.3 Flash","Z.ai","zai-org/GLM-5.3-Flash","unsloth/GLM-5.3-Flash-GGUF",None,320,18/320,.8,False,[86,90,92,86],"Très grand modèle à experts, réservé aux PC avec énormément de RAM. Excellent en code."),
 ("mistral-5-nano","Mistral 5 Nano (preview)","Mistral AI","mistralai/NemoChonk-Nano-95B-A7B-Preview","unsloth/NemoChonk-Nano-95B-A7B-Preview-GGUF","mistral-5-nano:95b-a7b",95.2,6.7/95.2,.5,True,[92,91,88,93],"Le plus complet de la liste pour un PC de bureau. Demande beaucoup de RAM."),
 ("muse-glimmer-1.5","Muse Glimmer 1.5 30B","Meta","meta-models/Muse-Glimmer-1.5-30B","unsloth/Muse-Glimmer-1.5-30B-GGUF","muse-glimmer:30b",29.6,1,.45,True,[88,86,89,91],"Modèle dense de premier plan. Idéal quand il tient entièrement dans la carte graphique."),
 ("qwen3.8-flash-next","Qwen 3.8 Flash Next","Alibaba Qwen","Qwen/Qwen3.8-Flash-Next","unsloth/Qwen3.8-Flash-Next-GGUF",None,125,6/125,.4,True,[85,86,85,84],"Grand modèle à experts dont une partie se lit directement sur le SSD."),
 ("qwen4-35b","Qwen4 35B A3B","Alibaba Qwen","Qwen/Qwen4-35B-A3B","unsloth/Qwen4-35B-A3B-GGUF","qwen4:35b-a3b",35,3/35,.3,True,[82,81,81,84],"Très rapide même à cheval sur la RAM. Une partie du modèle se lit sur le SSD."),
 ("inkling-2-mini","Inkling 2 Mini","Thinking Machines","thinkingmachines/Inkling-2-Mini","unsloth/Inkling-2-Mini-GGUF","inkling-2-mini:26b-a5b",26.1,5.4/26.1,.4,True,[75,77,72,78],"Polyvalent, bon avec les images et l'usage d'outils."),
 ("qwen3.8-27b","Qwen 3.8 27B","Alibaba Qwen","Qwen/Qwen3.8-27B","unsloth/Qwen3.8-27B-GGUF","qwen3.8:27b",27.3,1,.5,True,[76,78,75,78],"Dense et régulier, à l'aise partout."),
 ("nanbeige4.3-33b","Nanbeige 4.3 33B","Nanbeige","Nanbeige/Nanbeige4.3-33B","bartowski/Nanbeige_Nanbeige4.3-33B-GGUF",None,33.1,1,1.5,False,[74,71,80,75],"Dense, orienté développement logiciel."),
 ("ling-3.2-air","Ling 3.2 Air","inclusionAI","inclusionAI/Ling-3.2-air","bartowski/Ling-3.2-air-GGUF",None,124,5.5/124,.5,True,[75,73,78,75],"Grand modèle à experts, solide en code."),
 ("nemotron-cascade-3","Nemotron Cascade 3 30B A3B","NVIDIA","nvidia/Nemotron-Labs-Cascade-3-30B-A3B","bartowski/Nemotron-Labs-Cascade-3-30B-A3B-GGUF",None,31.6,3/30,.2,False,[64,60,77,66],"Spécialisé dans le code agentique, rapide."),
 ("qwen3.5-122b","Qwen 3.5 122B A10B","Alibaba Qwen","Qwen/Qwen3.5-122B-A10B","unsloth/Qwen3.5-122B-A10B-GGUF","qwen3.5:122b-a10b",122,10/122,.5,True,[70,74,68,70],"Grand modèle polyvalent de la génération précédente."),
 ("qwen3.6-27b","Qwen 3.6 27B","Alibaba Qwen","Qwen/Qwen3.6-27B","unsloth/Qwen3.6-27B-GGUF","qwen3.6:27b",26.9,1,.5,True,[69,71,70,70],"Dense, génération précédente."),
 ("qwen3.6-35b","Qwen 3.6 35B A3B","Alibaba Qwen","Qwen/Qwen3.6-35B-A3B","unsloth/Qwen3.6-35B-A3B-GGUF","qwen3.6:35b",34.7,3/35,.3,True,[66,68,66,68],"Modèle à experts rapide, génération précédente."),
 ("gemma-4-31b","Gemma 4 31B","Google","google/gemma-4-31B-it","unsloth/gemma-4-31B-it-GGUF","gemma4:31b",30.7,1,1.0,True,[68,78,62,66],"Très agréable en conversation et en rédaction."),
 ("gemma-4-26b","Gemma 4 26B A4B","Google","google/gemma-4-26B-A4B-it","unsloth/gemma-4-26B-A4B-it-GGUF","gemma4:26b",25.2,4/26,.5,True,[63,73,57,62],"Bonne conversation, rapide grâce à ses experts."),
 ("gemma-4-12b","Gemma 4 12B","Google","google/gemma-4-12B-it","unsloth/gemma-4-12b-it-GGUF","gemma4:12b",11.9,1,.5,True,[57,67,53,57],"Bon compagnon de discussion pour 12 Go de VRAM."),
 ("gemma-4-e4b","Gemma 4 E4B","Google","google/gemma-4-E4B-it","unsloth/gemma-4-E4B-it-GGUF","gemma4:e4b",7.5,1,.2,True,[45,54,38,46],"Petit modèle conversationnel, comprend images et son."),
 ("gemma-4-e2b","Gemma 4 E2B","Google","google/gemma-4-E2B-it","unsloth/gemma-4-E2B-it-GGUF","gemma4:e2b",4.6,1,.12,True,[37,45,29,38],"Très léger, pour les PC modestes."),
 ("gpt-oss-120b","gpt-oss 120B","OpenAI","openai/gpt-oss-120b","unsloth/gpt-oss-120b-GGUF","gpt-oss:120b",116.8,5.1/116.8,.4,False,[66,67,63,66],"Raisonnement solide, demande beaucoup de RAM."),
 ("gpt-oss-20b","gpt-oss 20B","OpenAI","openai/gpt-oss-20b","unsloth/gpt-oss-20b-GGUF","gpt-oss:20b",20.9,3.6/20.9,.25,False,[55,56,54,57],"Très rapide, tient dans 16 Go de VRAM."),
 ("devstral-small-2","Devstral Small 2 24B","Mistral AI","mistralai/Devstral-Small-2-24B-Instruct-2512","unsloth/Devstral-Small-2-24B-Instruct-2512-GGUF","devstral-small-2:24b",23.6,1,1.2,True,[52,50,65,55],"Conçu pour les agents de code."),
 ("qwen3-coder-next","Qwen3 Coder Next","Alibaba Qwen","Qwen/Qwen3-Coder-Next","unsloth/Qwen3-Coder-Next-GGUF","qwen3-coder-next:q4_K_M",79.7,3/80,.3,False,[60,56,69,60],"Spécialiste du code à experts."),
 ("glm-4.7-flash","GLM 4.7 Flash","Z.ai","zai-org/GLM-4.7-Flash","unsloth/GLM-4.7-Flash-GGUF","glm-4.7-flash:q4_K_M",29.9,3/30,.4,False,[58,58,62,60],"Modèle à experts correct en code et outils."),
 ("granite-4.2-30b","Granite 4.2 30B","IBM","ibm-granite/granite-4.2-30b","bartowski/granite-4.2-30b-GGUF","granite4.2:30b",29.3,1,1.1,False,[60,58,60,65],"Pensé pour les tâches d'entreprise : extraction, résumé, outils."),
 ("granite-4.2-8b","Granite 4.2 8B","IBM","ibm-granite/granite-4.2-8b","bartowski/granite-4.2-8b-GGUF","granite4.2:8b",8.8,1,.6,False,[51,48,50,57],"Fiable pour l'extraction et l'appel d'outils."),
 ("granite-4.2-3b","Granite 4.2 3B","IBM","ibm-granite/granite-4.2-3b","bartowski/granite-4.2-3b-GGUF","granite4.2:3b",3.7,1,.3,False,[39,39,38,44],"Petites tâches automatiques sur PC modeste."),
 ("qwen3.5-9b","Qwen 3.5 9B","Alibaba Qwen","Qwen/Qwen3.5-9B","unsloth/Qwen3.5-9B-GGUF","qwen3.5:9b",9.0,1,.3,True,[57,60,55,58],"La valeur sûre pour 8 Go de VRAM."),
 ("qwen3.5-4b","Qwen 3.5 4B","Alibaba Qwen","Qwen/Qwen3.5-4B","unsloth/Qwen3.5-4B-GGUF","qwen3.5:4b",4.2,1,.18,True,[47,50,45,49],"Étonnamment capable pour 4 Go de VRAM."),
 ("qwen3.5-2b","Qwen 3.5 2B","Alibaba Qwen","Qwen/Qwen3.5-2B","unsloth/Qwen3.5-2B-GGUF","qwen3.5:2b",1.9,1,.1,True,[34,37,28,36],"Pour 2 Go de VRAM ou un vieux processeur."),
 ("qwen3.5-0.8b","Qwen 3.5 0.8B","Alibaba Qwen","Qwen/Qwen3.5-0.8B","unsloth/Qwen3.5-0.8B-GGUF","qwen3.5:0.8b",.8,1,.06,True,[20,22,14,22],"Le minimum vital, fonctionne partout."),
 ("nemotron-3-nano-4b","Nemotron 3 Nano 4B","NVIDIA","nvidia/NVIDIA-Nemotron-3-Nano-4B-BF16","unsloth/NVIDIA-Nemotron-3-Nano-4B-GGUF","nemotron-3-nano:4b",4.0,1,.12,False,[44,43,40,47],"Petit modèle économe en mémoire."),
 ("nanbeige4.3-3b","Nanbeige 4.3 3B","Nanbeige","Nanbeige/Nanbeige4.3-3B","Nanbeige/Nanbeige4.3-3B-GGUF",None,4.2,1,.2,False,[48,43,57,51],"Petit modèle très orienté code et agents. Notes surtout annoncées par l'éditeur."),
 ("lfm3-1.7b","LFM3 1.7B","Liquid AI","LiquidAI/LFM3-1.7B","bartowski/LFM3-1.7B-GGUF","lfm3:1.7b",1.7,1,.06,False,[38,37,34,43],"Minuscule et vif, bon pour les tâches simples."),
 ("lfm2.5-24b","LFM2.5 24B A2B","Liquid AI","LiquidAI/LFM2.5-24B-A2B","unsloth/LFM2.5-24B-A2B-GGUF","lfm2.5:24b",24.0,2/24,.2,False,[47,49,41,51],"Ultra rapide, y compris sans carte graphique."),
]
# Moyenne (%) sur les 8 tests d'agents de l'étude OpenJarvis (arXiv 2605.17172, tableau 5).
OPENJARVIS = {"qwen3.5-9b": 67.4, "qwen3.5-122b": 80.3, "gemma-4-e4b": 50.1, "gemma-4-26b": 75.1}

def jarvis_score(id_, q):
    """Note OpenJarvis : les résultats de l'étude ramenés à notre échelle, sinon une estimation (tâches et outils d'abord)."""
    if id_ in OPENJARVIS: return round(OPENJARVIS[id_] * .795 + 6.2)
    return round(q[3] * .6 + q[2] * .2 + q[0] * .2)

KEEP = ["IQ2_S","IQ2_M","Q2_K_XL","Q2_K","IQ3_XXS","IQ3_S","Q3_K_M","Q3_K_XL","IQ4_XS","Q4_K_M","Q4_K_XL","Q5_K_M","Q5_K_XL","Q6_K","Q6_K_XL","Q8_0"]

def model(row):
    id_, name, pub, repo, gguf, oll, par, act, kv, vis, q, desc = row
    d = api(f"models/{gguf}?blobs=true")
    sizes, shards, engram = {}, {}, {}
    for f in d["siblings"]:
        n = f["rfilename"].split("/")[-1]; s = f.get("size") or 0
        e = re.search(r"engram-(\w+)\.gguf_file$", n)
        if e: engram[e[1]] = s; continue
        m = re.match(r"^(.*?)(?:-\d{5}-of-\d{5})?\.gguf$", n)
        if not m or re.search(r"mmproj|imatrix|mtp|dflash|draft|qat|(^|/)MTP", f["rfilename"], re.I): continue
        k = next((("UD-" if "UD-" in m[1] else "")+x for x in sorted(KEEP, key=len, reverse=True) if re.search(r"[-.]"+x+"$", m[1])), None)
        if k: sizes[k] = sizes.get(k,0)+s; shards[k] = shards.get(k,0)+1
    out = []
    for k, s in sorted(sizes.items(), key=lambda a: a[1]):
        base = k.replace("UD-","")
        if not k.startswith("UD-") and "UD-"+base in sizes: continue
        if s/1e9 < par*.2: continue  # fichier annexe (brouillon spéculatif), pas le modèle
        bits = int(re.search(r"Q(\d)", base)[1])
        eng = (engram["IQ4_NL"] if bits <= 4 else engram["Q5_1"] if bits == 5 else engram["Q8_0"]) if engram else 0
        out.append(dict(name=k, gb=round((s-eng)/1e9,2), engram_gb=round(eng/1e9,2), sharded=shards[k]>1))
    assert out, gguf
    card = api("models/"+repo)
    lic = (card.get("cardData") or {}).get("license") or "?"
    if lic == "other": lic = (card.get("cardData") or {}).get("license_name") or "licence spécifique"
    return dict(id=id_, name=name, publisher=pub, repo=repo, gguf=gguf, ollama=oll, params_b=par, active=round(act,4),
                kv_gb_8k=kv, vision=vis, license=lic, scores=q+[jarvis_score(id_, q)], openjarvis=OPENJARVIS.get(id_), summary=desc, quants=out)

BAD = re.compile(r"uncens|ablit|heretic|oblit|unbound|nsfw|porn|hentai|erot|jailbreak|unfilter|roleplay|girl|waifu|xxx|steering|gguf|gptq|awq|nvfp4|mxfp|fp8|bf16|int4|int8|4bit|8bit|mlx|onnx|exl|openvino|quant|lora|tiny-random|-test|dummy|fork|clone", re.I)
CATS = [("text-generation","Texte",260),("image-text-to-text","Texte + image",160),("any-to-any","Multimodal",40),("text-to-image","Image",120),
        ("image-to-image","Image",40),("text-to-video","Vidéo",50),("image-to-video","Vidéo",40),("automatic-speech-recognition","Transcription",60),
        ("text-to-speech","Voix",70),("text-to-audio","Musique et son",30),("image-to-3d","3D",60),("text-to-3d","3D",25),
        ("feature-extraction","Recherche (embeddings)",30),("sentence-similarity","Recherche (embeddings)",40),("translation","Traduction",30)]

def ollama():
    s = fetch("https://ollama.com/library"); out = []
    for b in s.split('href="/library/')[1:]:
        name = b[:b.index('"')]
        d = re.search(r"<p class=\"max-w-lg[^>]*>(.*?)</p>", b, re.S)
        tags = [t.strip() for t in re.findall(r">([^<>]+)</span>", b)]
        sizes = [t for t in tags if re.fullmatch(r"(\d+x)?e?[\d.]+[bmt]", t)]
        caps = [t for t in tags if t in ("tools","thinking","vision","embedding","audio","cloud")]
        if "cloud" in caps and not sizes: continue
        cat = "Recherche (embeddings)" if "embedding" in caps else "Texte + image" if "vision" in caps else "Texte"
        if BAD.search(name): continue
        # plus petite variante en milliards de paramètres
        par = [float(re.sub(r"[^\d.]","",x.split("x")[-1]))*(.001 if x.endswith("m") else 1000 if x.endswith("t") else 1)*(int(x.split("x")[0]) if "x" in x else 1) for x in sizes]
        out.append(dict(name=name, by="Ollama", cat=cat, url="https://ollama.com/library/"+name, src="Ollama", params_b=min(par) if par else None,
                        sizes=sizes, desc=html.unescape(d[1]).strip()[:220] if d else ""))
    return out

def hf(c):
    tag, cat, n = c; out = []
    p = f"models?pipeline_tag={tag}&sort=downloads&direction=-1&limit={n*2}&expand[]=safetensors&expand[]=downloads&expand[]=gated&expand[]=tags"
    for m in api(p):
        if BAD.search(m["id"]) or not re.search("[A-Za-z]", m["id"].split("/")[-1]) or "not-for-all-audiences" in m.get("tags",[]): continue
        by, name = m["id"].split("/",1) if "/" in m["id"] else ("?", m["id"])
        st = (m.get("safetensors") or {}).get("total")
        lic = next((t[8:] for t in m.get("tags",[]) if t.startswith("license:")), None)
        out.append(dict(name=name, by=by, cat=cat, url=f"{HF}/{m['id']}", src="Hugging Face", params_b=round(st/1e9,2) if st else None,
                        sizes=[], desc="", license=lic, gated=bool(m.get("gated"))))
        if len(out) >= n: break
    return out

if __name__ == "__main__":
    with ThreadPoolExecutor(6) as p:
        models = list(p.map(model, M))
        cat = [x for l in p.map(hf, CATS) for x in l] + ollama()
    cat += [dict(name=r[1], by=r[2], cat="Texte + image" if r[9] else "Texte", url=f"{HF}/{r[3]}", src="Hugging Face",
                 params_b=r[6], sizes=[], desc=r[11], license=m["license"]) for r, m in zip(M, models)][::-1]
    cat.reverse()  # les fiches rédigées passent devant les doublons automatiques
    seen, uniq = set(), []
    for x in cat:
        if x["url"] not in seen: seen.add(x["url"]); uniq.append(x)
    uniq.sort(key=lambda x: x["name"].lower())
    (DATA/"models.json").write_text(json.dumps(models, ensure_ascii=False, indent=1), encoding="utf-8")
    (DATA/"catalog.json").write_text(json.dumps(uniq, ensure_ascii=False, separators=(",",":")), encoding="utf-8")
    print(len(models), "modèles classés ;", len(uniq), "entrées de catalogue")
