#/usr/bin/env python3

from pathlib import Path
import shutil
import argparse

files_to_copy = [
    "AvatarExcelConfigData.json",
    "AvatarSkillDepotExcelConfigData.json",
    "DisplayItemExcelConfigData.json",
    "MaterialExcelConfigData.json",
    "ReliquaryAffixExcelConfigData.json",
    "ReliquaryExcelConfigData.json",
    "ReliquaryMainPropExcelConfigData.json",
    "TextMapEN.json",
    "WeaponExcelConfigData.json"
]

parser = argparse.ArgumentParser()
parser.add_argument("source_dir", type=Path)
args = parser.parse_args()

for file_to_copy in files_to_copy:
    if file_to_copy == "TextMapEN.json":
        source_path = args.source_dir / "TextMap" / "TextMapEN.json"
    else:
        source_path = args.source_dir / "ExcelBinOutput" / file_to_copy

    shutil.copyfile(source_path, Path(".") / file_to_copy)

exec(open("trim_textmap.py").read())