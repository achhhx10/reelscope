#!/usr/bin/env python3
"""Importe les nouveaux reels (transcrits a la main) dans la base de ReelScope.

Pourquoi ce script existe
-------------------------
La lecture visuelle des 72 planches a produit des noms d'outils verifies, mais
la base de l'application (/Library/Application Support/ReelScope/reelscope.tsv)
ne contient AUCUN de ces reels : ils ont ete transcrits par les scripts de
reelscope-bridge, hors de l'application. Sans import, le catalogue d'outils de
l'app ne peut pas afficher les noms verifies — ils restent dans un JSON que
seule la chaine externe lit.

Ce qui est ecrit : une ligne REEL par code, au format REELSCOPE1 (15 colonnes,
champs echappes \\t / \\n). Les champs date, auteur et duree viennent des
transcripts horodates quand ils existent.

Usage :
    python3 importer_dans_app.py --dry-run   # montre ce qui serait ecrit
    python3 importer_dans_app.py             # ecrit dans reelscope.tsv
"""

import argparse
import json
import pathlib
import shutil
import sys
import time

BRIDGE = pathlib.Path(__file__).resolve().parent
APP_DIR = pathlib.Path.home() / "Library/Application Support/ReelScope"
TSV = APP_DIR / "reelscope.tsv"


def esc(s: str) -> str:
    """Echappement attendu par le parseur Rust (cf. model.rs::esc)."""
    return s.replace("\\", "\\\\").replace("\t", "\\t").replace("\n", "\\n").replace("\r", "")


def charge():
    horodates = json.loads((BRIDGE / "transcripts_horodates.json").read_text())["reels"]
    posts = json.loads((BRIDGE / "saved_posts.json").read_text())["saved_saved_media"]
    releves = json.loads((BRIDGE / "noms_releves.json").read_text())

    urls = {}
    for p in posts:
        href = p.get("href", "")
        if not href:
            continue
        code = href.rstrip("/").rsplit("/", 1)[-1]
        if code:
            urls[code] = href
    return horodates, urls, releves


def construis_lignes(horodates, urls, releves):
    """Rend [(code, ligne_tsv, transcript_vide)]."""
    lignes = []
    for code, data in horodates.items():
        url = data.get("url") or urls.get(code, "")
        if not url:
            continue
        transcript = (data.get("transcript") or "").strip()
        duree = int(round(data.get("duree_s") or 0))
        # Une publication sans parole (photo, carrousel) est marquee `skip` :
        # sans ca, une actualisation quotidienne la retenterait indefiniment.
        skip = ""
        if data.get("muet"):
            skip = "sans parole"
        elif not transcript:
            skip = "transcript vide"
        lignes.append((code, url, transcript, duree, skip, releves.get(code)))
    return lignes


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--dry-run", action="store_true")
    args = ap.parse_args()

    if not TSV.exists():
        sys.exit(f"base introuvable : {TSV}")

    text = TSV.read_text()
    if not text.startswith("REELSCOPE1"):
        sys.exit("format de base inattendu (en-tete REELSCOPE1 absent)")

    horodates, urls, releves = charge()
    lignes = construis_lignes(horodates, urls, releves)
    print(f"reels candidats a l'import : {len(lignes)}")

    deja = [c for c, *_ in lignes if c in text]
    neufs = [l for l in lignes if l[0] not in text]
    print(f"deja presents dans la base : {len(deja)}")
    print(f"a importer                : {len(neufs)}")

    if args.dry_run:
        for code, url, tr, duree, skip, nom in neufs[:8]:
            apercu = (tr[:60] + "…") if len(tr) > 60 else tr
            print(f"  {code:14} {duree:>4}s  {skip or '-':16} {apercu}")
        if neufs:
            print(f"  … et {len(neufs) - 8} autre(s)")
        return

    # ID max existant : on repart au-dessus pour ne jamais ecraser un reel.
    max_id = 0
    for line in text.splitlines():
        if line.startswith("REEL\t"):
            try:
                max_id = max(max_id, int(line.split("\t")[1]))
            except (IndexError, ValueError):
                pass

    out = []
    for i, (code, url, tr, duree, skip, nom) in enumerate(neufs, start=1):
        # date vide : le parseur Rust la remplace par la date du fichier, ici
        # aujourd'hui, puisque ces reels viennent d'etre traites.
        out.append(
            "REEL\t{}\t0\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t0\t\tfr\t{}\t{}".format(
                max_id + i,
                time.strftime("%Y-%m-%d"),
                "Instagram",
                "À classer",
                esc(f"Reel {code}"),
                esc(url),
                duree,
                esc(tr),
                esc(skip),
                "",
            )
        )

    if not out:
        print("rien a importer")
        return

    bak = TSV.with_suffix(f".tsv.bak-import-{time.strftime('%Y%m%d-%H%M%S')}")
    shutil.copy2(TSV, bak)
    print(f"sauvegarde : {bak.name}")

    # Insertion AVANT les lignes LOG (le parseur les relit en fin de fichier).
    lines = text.splitlines()
    log_idx = [i for i, l in enumerate(lines) if l.startswith("LOG\t")]
    pos = log_idx[0] if log_idx else len(lines)
    nouvelles = lines[:pos] + out + lines[pos:]
    TSV.write_text("\n".join(nouvelles) + "\n")
    print(f"ecrit : {len(out)} reel(s) dans {TSV}")
    print(f"total lignes : {len(lines)} -> {len(nouvelles)}")


if __name__ == "__main__":
    main()
