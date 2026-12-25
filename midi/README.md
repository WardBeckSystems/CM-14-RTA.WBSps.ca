# MIDI 2.0 profile: RTA.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `tools/midi2_profiles.py`; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## racks (bucket CONTROL, 19)

Profile `7D 00 00 13 01`. Resources: ResourceList, DeviceInfo, State.

| Parameter | Kind |
|---|---|
| `racks/cm-14/avg` | number |
| `racks/cm-14/insert` | bool |
| `racks/cm-14/octave` | bool |
| `racks/cm-14/on` | bool |
| `racks/cm-14/out_db` | number |
| `racks/cm-14/out_drive` | number |
| `racks/cm-14/peak` | bool |
| `racks/cm-14/pre_drive` | number |
| `racks/cm-14/pre_gain_db` | number |
| `racks/cm-14/reset` | action |
| `racks/cm-14/top_db` | number |
| `racks/cm-14/weight` | number |
