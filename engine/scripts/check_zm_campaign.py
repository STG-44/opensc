"""Exercise CH01 across separate game processes in a disposable profile."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile


def check(game, data, root):
    slot = root / "campaign.json"
    report = root / "report.json"
    profile = str(root / "profile")
    env = dict(os.environ, OPENSC_HOME=profile, ZERO_MANDATE_HOME=profile)
    env.pop("SHADOW_GAME_DIR", None)

    def run(mode, seconds=0, inspect=None, *, revisit=False, failure=None, output=report, extra=()):
        args = [game, "--campaign", mode, "--campaign-file", slot,
                "--player-json", output, "--player-seconds", str(seconds)]
        if data:
            args.extend(["--game-dir", data])
        if inspect:
            args.extend(["--m01-inspect", inspect])
        if revisit:
            args.extend(["--m01-revisit", "on"])
        args.extend(extra)
        report.unlink(missing_ok=True)
        proc = subprocess.run(args, cwd=root, env=env, capture_output=True,
                              encoding="utf-8", timeout=120)
        if failure is not None:
            assert proc.returncode != 0 and failure in proc.stderr, proc.stderr
            assert not report.exists()
            return
        assert proc.returncode == 0, proc.stderr
        return json.loads(report.read_bytes())

    def check_footsteps(scene, materials):
        # CH01 starts with Keller and Weber in character ID order.
        previous = {}
        for event in scene["footsteps"]:
            character = event["character"]
            assert character in (1, 2)
            frame = event["frame"]
            trace = scene["squad"][character - 1]["trace_metres"]
            assert 1 <= frame < len(trace)
            assert any(trace[frame][axis] != trace[frame - 1][axis] for axis in (0, 2))
            assert sum((trace[frame][i] - event["position"][i]) ** 2 for i in (0, 2)) < 1
            assert 0 < event["level"] <= 1 and event["variant"] in (0, 1, 2)
            if character in previous:
                assert previous[character]["frame"] < frame
                assert previous[character]["variant"] != event["variant"]
            previous[character] = event
        assert set(previous) == {1, 2}
        assert materials <= {event["surface"] for event in scene["footsteps"]}

    run("continue", failure="")
    first = run("new", 45, "otto,otto-lamp,lease-desk")
    check_footsteps(first, {"gravel", "boards"})
    assert first["player"]["name"] == "NPC_KELLER"
    assert first["player"]["source"]["model"] == "zm-ch01-fixture"
    assert first["campaign"]["commander"] == 1 and len(first["squad"]) == 2
    key = first["campaign"]["id"]
    assert first["campaign"]["settlements"] == 0
    assert first["mission"]["side_objectives"][0]["status"] == "completed"
    contact = first["campaign"]["district"]
    assert contact["contact"] == "NPC_OTTO" and contact["encounters"] == ["arrival"]
    assert contact["remembered_help"] == "CH01.side.01"
    assert contact["conversation"] == {"speaker": 1, "reply": "accept"}
    evidence = first["campaign"]["archive"]
    assert evidence["history"]["briefing"] is None
    assert evidence["knowledge"] == [
        {"person": 1, "sources": {"CH01.item.01": "read"}},
        {"person": 2, "sources": {"CH01.item.01": "unknown"}},
    ]
    before = slot.read_bytes()
    run("continue", revisit=True, failure="completed arrival")
    run("continue", output=slot, failure="separate files")
    level = root / "profile" / "game" / "zero-mandate-audio.json"
    level.parent.mkdir(parents=True, exist_ok=True)
    settings = b'{"version":1,"percent":40}'
    level.write_bytes(settings)
    run("continue", output=level, failure="separate files")
    assert level.read_bytes() == settings
    assert slot.read_bytes() == before
    mid = run("continue", 100, "inventory-cabinet,archive-box,briefing-table,briefing-table")
    check_footsteps(mid, {"boards", "rug"})
    result = mid["campaign"]
    assert result["settlements"] == 1 and result["headquarters"] == "M01"
    assert len(result["items"]) == 2 and len({item["id"] for item in result["items"]}) == 2
    assert all(item["location"] == "company_storage" for item in result["items"])
    assert [item.get("wear_slot") for item in result["items"]] == ["outerwear", None]
    assert result["id"] == key and mid["mission"]["manifest_mismatch"]
    assert result["outcome"]["cash_delta_pfennigs"] == 0
    assert result["journal"] == [] and result["finances"]["postings"] == 0
    assert result["outcome"]["elapsed_minutes"] > 0
    assert first["campaign"]["premises"] == {
        "door_closed": False, "cabinet_open": False, "lights_off": False, "lamp_moved": False,
    }
    assert result["premises"]["cabinet_open"]
    archive = result["archive"]
    assert archive["history"]["briefing"] == {
        "speaker": 1, "recipients": [2], "minute": result["outcome"]["elapsed_minutes"],
    }
    docs = {"CH01.item.01", "CH01.item.03", "CH01.item.04"}
    assert len(archive["history"]["readings"]) == 3
    assert archive["knowledge"][0]["sources"] == dict.fromkeys(docs, "read")
    assert archive["knowledge"][1]["sources"] == dict.fromkeys(docs, "briefing")
    assert mid["last_context"]["result"] == "The team already received the report."
    after = run("continue", 45, "otto,briefing-table", revisit=True)
    assert after["mission"]["dry_room_offered"]
    assert after["campaign"]["district"]["encounters"] == ["arrival", "return"]
    assert after["campaign"]["outcome"] == result["outcome"]
    assert after["campaign"]["items"] == result["items"]
    assert after["campaign"]["archive"] == archive
    assert after["campaign"]["premises"] == result["premises"]
    again = run("continue")
    assert again["footsteps"] == []
    for field in ("mission", "campaign", "clock"):
        assert again[field] == after[field], field

    intact = slot.read_bytes()

    # Migrate a v7 issue to Weber. A transfer to a backpack must not dress her.
    file = json.loads(intact)
    file["version"] = 7
    body = json.loads(file["payload"])
    del body["state"]["initial_company"]["items"][0]["wear_slot"]

    def transfer(snapshot, payload, item, source, destination):
        state = payload["state"]
        state["events"].append({"transfer": {
            "campaign": state["id"], "expected_revision": state["revision"],
            "item": item, "from": source, "to": destination,
        }})
        state["revision"] += 1
        payload["link"]["revision"] += 1
        snapshot["payload"] = json.dumps(payload)
        snapshot["sha256"] = hashlib.sha256(snapshot["payload"].encode()).hexdigest()
        slot.write_text(json.dumps(snapshot), encoding="utf-8")

    transfer(file, body, 1, "company_storage", {"character": 2})
    migrated = run("continue")["campaign"]
    assert migrated["items"][0]["location"] == {"character": 2}
    assert migrated["items"][0]["wear_slot"] == "outerwear"
    file = json.loads(slot.read_bytes())
    assert file["version"] == 8
    body = json.loads(file["payload"])
    transfer(file, body, 1, {"character": 2}, {"worn": 2})
    dressed = run("continue")["campaign"]
    assert dressed["items"][0]["location"] == {"worn": 2}
    assert dressed["items"][0]["owner"] == "company"
    assert dressed["settlements"] == 1 and dressed["outcome"] == result["outcome"]
    assert run("continue")["campaign"] == dressed
    slot.write_bytes(intact)

    def reject(content, reason):
        slot.write_bytes(content)
        run("continue", failure=reason)
        assert slot.read_bytes() == content

    reject(intact[:50], "EOF")
    file = json.loads(intact)
    file["version"] += 1
    reject(json.dumps(file).encode(), "unsupported campaign")
    file = json.loads(intact)
    file["sha256"] = "invalid"
    reject(json.dumps(file).encode(), "checksum mismatch")
    file = json.loads(intact)
    body = json.loads(file["payload"])
    body["link"]["revision"] = 0
    file["payload"] = json.dumps(body)
    file["sha256"] = hashlib.sha256(file["payload"].encode()).hexdigest()
    reject(json.dumps(file).encode(), "inconsistent CH01")
    run("new", failure="cannot replace")
    assert slot.read_bytes() == json.dumps(file).encode()

    slot.unlink()
    night = run("new", 110, "otto,otto,lease-desk,inventory-cabinet,archive-box,briefing-table",
                extra=("--time-of-day", "23", "--weather", "clear"))
    assert night["campaign"]["settlements"] == 1
    district = night["campaign"]["district"]
    assert district["location"] == "home" and district["encounters"] == ["arrival_notice"]
    assert district["remembered_help"] is None
    assert run("continue")["campaign"]["district"] == district
    visit = run("continue", 40, "otto,otto", revisit=True)["campaign"]["district"]
    assert visit["location"] == "otto" and not visit["room_offered"]
    assert visit["encounters"] == ["return", "arrival_notice"]
    rain = run("new", 30, "otto,otto-lamp", extra=("--time-of-day", "8", "--weather", "downpour"))
    contact = rain["campaign"]["district"]
    assert contact["activity"] == "sheltering" and contact["encounters"] == ["arrival_notice"]
    assert rain["mission"]["side_objectives"][0]["status"] == "locked"
    assert run("continue")["campaign"]["district"] == contact

    # The timber case still leads to the east cover marker and never grants loot.
    cover = run("new", 15, "roadside-crate")
    assert cover["last_context"]["object"] == "roadside-crate"
    assert cover["player"]["motion"] == "low-rest" and not cover["squad"][0]["route_failed"]
    x, _, z = cover["player"]["position_metres"]
    assert abs(x - 1784.1) < 0.1 and abs(z + 2385.0) < 0.1
    assert cover["campaign"]["items"] == first["campaign"]["items"]
    assert cover["campaign"]["settlements"] == 0

    later = run("new", 25, "otto:later,otto-lamp")
    assert later["mission"]["side_objectives"][0]["status"] == "locked"
    assert later["campaign"]["district"]["conversation"] == {"speaker": 1, "reply": "later"}
    helped = run("continue", 40, "otto:accept,otto-lamp,otto")
    assert helped["campaign"]["district"]["remembered_help"] == "CH01.side.01"
    assert helped["campaign"]["district"]["encounters"] == ["arrival"]
    refused = run("new", 20, "otto:decline")
    assert refused["campaign"]["district"]["conversation"] == {"speaker": 1, "reply": "decline"}
    done = run("continue", 110, "otto,otto-lamp,lease-desk,inventory-cabinet,archive-box,briefing-table")
    assert done["campaign"]["settlements"] == 1 and done["campaign"]["journal"] == []
    assert done["campaign"]["district"]["remembered_help"] is None
    back = run("continue", 25, "otto", revisit=True)
    assert not back["mission"]["dry_room_offered"]
    assert back["campaign"]["district"]["conversation"]["reply"] == "decline"
    assert back["campaign"]["district"]["encounters"] == ["arrival", "return"]
    assert run("continue")["campaign"] == back["campaign"]

    saved = slot.read_bytes()

    def tamper(change):
        file = json.loads(saved)
        payload = json.loads(file["payload"])
        change(payload)
        file["payload"] = json.dumps(payload)
        file["sha256"] = hashlib.sha256(file["payload"].encode()).hexdigest()
        reject(json.dumps(file).encode(), "inconsistent CH01")

    tamper(lambda p: p["district"]["exchange"].update(speaker=99))
    tamper(lambda p: p["district"]["exchange"].update(reply="accept"))
    tamper(lambda p: p["archive"]["briefing"]["recipients"].append(2))
    tamper(lambda p: p["archive"]["readings"].pop())
    tamper(lambda p: p["archive"]["readings"][0].update(reader=99))
    tamper(lambda p: p["archive"]["briefing"].update(minute=999))

    # Load a snapshot with every fixture changed while the actors are clear of the door.
    file = json.loads(saved)
    payload = json.loads(file["payload"])
    changed = {"door_closed": True, "cabinet_open": False, "lights_off": True, "lamp_moved": True}
    payload["scene"]["premises"] = changed
    file["payload"] = json.dumps(payload)
    file["sha256"] = hashlib.sha256(file["payload"].encode()).hexdigest()
    slot.write_bytes(json.dumps(file).encode())
    assert run("continue")["campaign"]["premises"] == changed
    blocked = run("continue", 15, "lease-desk")
    assert blocked["last_context"]["result"].startswith("HQ door closed")
    assert blocked["campaign"]["premises"] == changed
    assert blocked["campaign"]["archive"]["history"] == payload["archive"]
    print("CH01 settlement, choices, archive, HQ objects, return visit and save protection passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("game", type=Path)
    parser.add_argument("--game-dir", type=Path)
    options = parser.parse_args()
    with tempfile.TemporaryDirectory() as directory:
        check(options.game.resolve(), options.game_dir and options.game_dir.resolve(),
              Path(directory))
