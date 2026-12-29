"""Give every party in assets/world_2026.json an invented name and acronym.

Party ids stay unchanged: saves and game logic refer to them. Names quoted in
politician biographies and role titles are updated too. Safe to run again.
"""
import json
import re
from pathlib import Path

WORLD = Path(__file__).resolve().parent.parent / "assets" / "world_2026.json"

# Hand-written nations: party id -> (name, acronym)
BY_ID = {
    "it_avs": ("Radura Verde", "RAD"), "it_m5s": ("Meridiana Civica", "MER"),
    "it_pd": ("Fucina Progressista", "FUC"), "it_az": ("Timone Liberale", "TIM"),
    "it_fdi": ("Bastione Nazionale", "BAS"), "it_lega": ("Arcata delle Autonomie", "ARC"),
    "it_fi": ("Cardine Moderato", "CAR"),
    "us_prog": ("Fucina Sociale", "FUC"), "us_dem": ("Patto della Lanterna", "LAN"),
    "us_ind": ("Ponte Indipendente", "PON"), "us_gop": ("Unione del Pilastro", "PIL"),
    "us_free": ("Frontiera Popolare", "FRO"),
    "uk_green": ("Brughiera Verde", "BRU"), "uk_lab": ("Telaio del Lavoro", "TEL"),
    "uk_ld": ("Scogliera Liberale", "SCO"), "uk_con": ("Quadrante Conservatore", "QUA"),
    "uk_ref": ("Vessillo Sovrano", "VES"),
    "fr_lfi": ("Barricata Sociale", "BAR"), "fr_ps": ("Vigna Ecologista", "VIG"),
    "fr_ren": ("Prisma Centrista", "PRI"), "fr_lr": ("Loggia Moderata", "LOG"),
    "fr_rn": ("Torre Nazionale", "TOR"),
    "de_linke": ("Incudine Sociale", "INC"), "de_gruene": ("Betulla Ecologista", "BET"),
    "de_spd": ("Officina del Lavoro", "OFF"), "de_fdp": ("Bussola Liberale", "BUS"),
    "de_cdu": ("Chiave di Volta", "CDV"), "de_afd": ("Fortezza Sovranista", "FOR"),
    "es_sum": ("Mandorlo Verde", "MAN"), "es_psoe": ("Mulino Progressista", "MUL"),
    "es_reg": ("Mosaico dei Territori", "MOS"), "es_pp": ("Acquedotto Moderato", "ACQ"),
    "es_vox": ("Rocca Nazionale", "ROC"),
    "pl_lew": ("Ambra Sociale", "AMB"), "pl_ko": ("Vistola Civica", "VIS"),
    "pl_td": ("Aratro di Centro", "ARA"), "pl_pis": ("Campana Nazionale", "CAM"),
    "pl_kon": ("Scudo Sovranista", "SCU"),
    "hu_dk": ("Traghetto Democratico", "TRA"), "hu_tisza": ("Corrente Riformista", "COR"),
    "hu_mom": ("Germoglio Verde", "GER"), "hu_fid": ("Pianura Conservatrice", "PIA"),
    "hu_mh": ("Staffetta Patriottica", "STA"),
    "ru_kprf": ("Altoforno Popolare", "ALT"), "ru_sr": ("Bilancia Sociale", "BIL"),
    "ru_nl": ("Disgelo Riformista", "DIS"), "ru_er": ("Asse dello Stato", "ASS"),
    "ru_ldpr": ("Steppa Nazionale", "STE"),
    "ua_bat": ("Focolare Sociale", "FOC"), "ua_sn": ("Girasole Civico", "GIR"),
    "ua_hol": ("Corda Riformista", "COD"), "ua_es": ("Ponte Occidentale", "PON"),
    "ua_ind": ("Cantiere Indipendente", "CAN"),
    "tr_dem": ("Melograno dei Popoli", "MEL"), "tr_chp": ("Faro Laico", "FAR"),
    "tr_iyi": ("Clessidra Civica", "CLE"), "tr_akp": ("Cupola Conservatrice", "CUP"),
    "tr_mhp": ("Falco Nazionale", "FAL"),
    "il_lab": ("Terrazza Progressista", "TER"), "il_ya": ("Cedro Liberale", "CED"),
    "il_nu": ("Architrave Comune", "ARC"), "il_lik": ("Altura Nazionale", "ALT"),
    "il_rel": ("Lume della Tradizione", "LUM"),
    "in_left": ("Risaia Sociale", "RIS"), "in_inc": ("Ruota Progressista", "RUO"),
    "in_reg_opp": ("Delta delle Regioni", "DEL"), "in_nda": ("Intreccio Federale", "INT"),
    "in_bjp": ("Monsone Nazionale", "MON"),
    "jp_jcp": ("Lanterna Sociale", "LAN"), "jp_cdp": ("Ginkgo Costituzionale", "GIN"),
    "jp_ish": ("Onda Innovatrice", "OND"), "jp_kom": ("Pino Solidale", "PIN"),
    "jp_ldp": ("Portale Conservatore", "POR"),
    "cn_pcc_core": ("Consiglio della Giada", "GIA"), "cn_pcc_tech": ("Ingranaggio Tecnocratico", "ING"),
    "cn_pcc_prov": ("Delegazione delle Province", "DEL"), "cn_ref": ("Mercato e Riforma", "MER"),
    "cn_green": ("Bambù Ecologista", "BAM"),
    "br_pt": ("Fornace del Lavoro", "FOR"), "br_psb": ("Foresta Solidale", "FRS"),
    "br_cent": ("Crocevia di Centro", "CRO"), "br_pp": ("Altopiano Moderato", "ALT"),
    "br_pl": ("Tucano Conservatore", "TUC"),
}

# Shared templates: original name -> (name, acronym)
BY_NAME = {
    "Ala Sociale & Lavoro": ("Aratro Solidale", "ARA"),
    "Fronte Riformista Civico": ("Ponte Riformista", "PON"),
    "Blocco Tecnocratico": ("Compasso Tecnico", "COM"),
    "Partito di Governo Nazionale": ("Asse di Governo", "ASS"),
    "Conservatori Tradizionalisti": ("Radice Tradizionale", "RAD"),
    "Sinistra Verde": ("Felce Ecologista", "FEL"),
    "Partito Socialdemocratico": ("Telaio Sociale", "TEL"),
    "Centro Liberale": ("Bussola di Centro", "BUS"),
    "Unione Cristiano-Conservatrice": ("Campanile Conservatore", "CAM"),
    "Destra Sovranista": ("Scudo Sovrano", "SCU"),
    "Movimento Popolare": ("Marea Popolare", "MAR"),
    "Coalizione Nazionale Riformista": ("Cantiere Riformista", "CAN"),
    "Verdi & Civici": ("Sorgente Verde", "SOR"),
    "Partito Impresa & Mercato": ("Vela di Mercato", "VEL"),
    "Blocco Conservatore": ("Argine Conservatore", "ARG"),
    "Fronte Progressista": ("Fiaccola Progressista", "FIA"),
    "Partito Democratico Sociale": ("Mosaico Sociale", "MOS"),
    "Alleanza Civica": ("Agorà Civica", "AGO"),
    "Partito Liberale di Mercato": ("Rotta Liberale", "ROT"),
    "Destra Tradizionale": ("Colonna Tradizionale", "COL"),
    "Ecologisti & Sinistra": ("Laguna Ecologista", "LAG"),
    "Alleanza Socialdemocratica": ("Martello e Libro", "MEL"),
    "Partito Riformista di Centro": ("Cerniera di Centro", "CER"),
    "Partito Popolare Moderato": ("Portico Moderato", "POR"),
    "Blocco Nazional-Conservatore": ("Baluardo Nazionale", "BAL"),
    "Sinistra Ecologica": ("Muschio Ecologista", "MUS"),
    "Socialdemocratici": ("Fiordo Sociale", "FIO"),
    "Partito di Centro & Agrario": ("Fienile di Centro", "FIE"),
    "Partito Moderato Liberale": ("Molo Liberale", "MOL"),
    "Conservatori Nazionali": ("Drakkar Conservatore", "DRA"),
    "Commissione Riforme & Giovani": ("Consulta dei Giovani", "GIO"),
    "Comitato Sviluppo Economico": ("Consulta dello Sviluppo", "SVI"),
    "Consiglio Reale & Governo": ("Consulta della Corona", "COR"),
    "Camera Commercio & Finanza": ("Consulta dei Mercanti", "MER"),
    "Assemblea Tradizionale": ("Consulta degli Anziani", "ANZ"),
}

# Role titles that quote a party by something other than its acronym.
ROLE_ALIASES = {"uk_con": ["Conservative"]}

# Wording left dangling once the party it refers to has changed.
PHRASES = [
    ("Presidente del Meridiana Civica", "Presidente di Meridiana Civica"),
    ("Guida i Conservatori chiedendo", "Guida l’opposizione conservatrice chiedendo"),
    ("leader parlamentare LDP", "leader parlamentare di maggioranza"),
    ("Leader Democratica al Congresso", "Leader dell’Opposizione al Congresso"),
    ("opposizione democratica con", "opposizione progressista con"),
    ("deputato laburista", "deputato progressista"),
    ("parlamentare laburista", "parlamentare progressista"),
    ("ex parlamentare socialista", "ex parlamentare progressista"),
    ("leader cristiano-democratico", "leader moderato"),
]


def main() -> None:
    raw = WORLD.read_text(encoding="utf-8")
    world = json.loads(raw)
    invented = {name for name, _ in [*BY_ID.values(), *BY_NAME.values()]}
    renamed = texts = 0
    for nation in world["nations"]:
        parties = nation["parties"]
        by_old_name, by_old_short = {}, {}
        for party in parties:
            if party["name"] in invented:
                continue
            name, short = BY_ID.get(party["id"]) or BY_NAME[party["name"]]
            by_old_name[party["name"]] = name
            for alias in [party["short_name"], *ROLE_ALIASES.get(party["id"], [])]:
                by_old_short[alias] = short
            party["name"], party["short_name"] = name, short
            renamed += 1
        shorts = [party["short_name"] for party in parties]
        assert len(set(shorts)) == len(shorts), (nation["name"], shorts)
        if not by_old_name:
            continue
        # One pass, longest first, so a new name is never replaced again.
        names = re.compile("|".join(map(re.escape, sorted(by_old_name, key=len, reverse=True))))
        acronyms = re.compile(
            r"(?<![\w-])(" + "|".join(map(re.escape, sorted(by_old_short, key=len, reverse=True))) + r")(?![\w-])"
        )
        for person in nation["politicians"]:
            before = dict(person)
            for key in ("bio", "background", "role_title"):
                person[key] = names.sub(lambda m: by_old_name[m[0]], person[key] or "")
                for old, new in PHRASES:
                    person[key] = person[key].replace(old, new)
            # Only titles that name a party; "(MIT)" or "(CNI)" are agencies.
            if re.search(r"Leader|Capogruppo|Segretari|Responsabile|Commissione", person["role_title"] or ""):
                person["role_title"] = acronyms.sub(lambda m: by_old_short[m[0]], person["role_title"])
            texts += before != person
    out = json.dumps(world, ensure_ascii=False, separators=(",", ":"))
    WORLD.write_text(out + ("\n" if raw.endswith("\n") else ""), encoding="utf-8", newline="")
    print(f"{renamed} parties renamed, {texts} politicians updated")


if __name__ == "__main__":
    main()
