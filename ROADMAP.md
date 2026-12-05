# Waypoint roadmap

Updates and add-ons, from the owner and from Claude. Problems go in GitHub issues (the Gap form); this list is for new things. The owner reviews it on a printable checklist page (a claude.ai artifact, "Waypoint roadmap review") with the same IDs, and marks each item **Yes** (build it), *Later* (keep, not now) or no (drop it). Items with no mark are still undecided; don't build them.

Tags: **Offline** works with no internet, **Online** uses a free online service (off until switched on, like exchange rates), **Paid** needs a paid service. *Asked* marks the owner's own ideas.

Status: `[ ]` open, `[x]` done, `[-]` dropped, `[~]` later.

## Decisions so far (2026-10-24)

- **Yes:** A1, A2, A3, B1, B2, B3, B4, D1, D2, E3, F7, F8, F9, F10
- **Undecided:** C1, C2, C3, D3, D4, D5, E1, E2, E4, F1, F2, F3, F4, F5, F6, G1, G2

## Suggested order (2026-10-31)

A path through everything listed, earliest first. It's a suggestion: only items marked Yes get built, so the undecided ones in it still need a mark.

1. **Try it for real.** Done: the Dallas trip went through on 0.2.0 with no gaps reported.
2. **Undo first: F10.** Done.
3. **Planning tools: F8, F9 (done), then F6.** While SE Asia 2027 is still ideas, so the route can be tried both ways before anything is booked. All three reshape a whole trip, like moving the first day.
4. **Before you go: A3, A2, A1 (done), then D5, D1, D2.** A3 makes each traveller a person with details rather than a name; insurance (A2) and loyalty numbers (D5) hang off the same people. Vietnam and Cambodia need visas for October 2027, so A3 has a real deadline. The to-do list (D1) can then take "visa to apply for" from A3, and packing (D2) follows it.
5. **Small sharing wins: E1, E4, C3.** Calendar file, notes on the itinerary to share, baggage and seats on flights. Each is small and stands alone.
6. **On the trip: D3, D4, E2.** Spending each day, emergency and local information, tickets attached to bookings.
7. **Two people, one trip in the cloud: F5, then F1 and F2, then F3.** Merging item by item (F5) comes before a phone that can edit (F1), since that makes two editors far more likely. F1 and F2 share one Google Cloud project. Split costs (F3) build on A3's travellers.
8. **Paid or parked: C1, C2, F4, G1, G2.** Flight schedules and live status need paid services (C2 belongs with F1). Spreadsheet import (F4) only if old trips are worth bringing in. Maps and booking emails stay parked.

## A. Asked for after the first runs
- [x] **A1** Pet care while away: where the pets are boarded or who's minding them, drop-off and pick-up dates and times, contact, cost, status, notes. Covers dates like a stay; the Overview flags trip days with no care booked. *Offline, Asked* — **Yes**, done 2026-12-05
- [x] **A2** Travel insurance: insurer, policy number, who's covered, cover dates, the 24-hour emergency number, claims contact, excess, cost, notes. Near the top of the phone itinerary; the Overview flags trip days outside the cover. *Offline, Asked* — **Yes**, done 2026-12-05
- [x] **A3** Passports and visas: each traveller's passport number, country and expiry (flagged when it expires within six months of getting home); each visa or e-travel authorisation (ETA, ESTA and so on) with number, countries, valid dates, entries and cost. Visas still to apply for show on the Overview. *Offline, Asked* — **Yes**, done 2026-12-05

## B. Typing less
- [x] **B1** Time zones filled in from where a journey leaves and arrives: type "MEL", "LAX" or "Auckland" in From and To and both zones are set. Airports from OpenFlights' list; stations, ports and towns from GeoNames' list of towns over 15,000 people (about 2 MB). A zone set by hand is never overwritten. *Offline, Asked* — **Yes**, done 2026-10-24
- [x] **B2** Airline names from their codes: "NZ" becomes Air New Zealand (OpenFlights' airline list). *Offline* — **Yes**, done 2026-10-24
- [x] **B3** Places as you type: hotels and attractions with their address while typing a name, from Photon (OpenStreetMap data; free, no key, allows search as you type). A place picked this way could set its time zone too. *Online, Asked* — **Yes**, done 2026-10-24
- [x] **B4** Quicker dates: picking a day closes the calendar straight away (or on a double-click) instead of needing Save, and dates can be typed ("14/5"). *Offline, Asked* — **Yes**, done 2026-10-24

## C. Flights
- [ ] **C1** Flight times while planning: a flight number and date give the scheduled times, airports and terminal, from a schedule service such as AeroDataBox (check it reaches far enough ahead). *Paid, Asked*
- [ ] **C2** Live flight status on the day: actual departure, delays and landing, from the Flightradar24 API (its own paid plans, separate from a Silver or Gold account; flights in the air and already flown, not future schedules) or similar. Belongs with the live phone page (F1). *Paid, Asked*
- [ ] **C3** Baggage allowance, seat and meal on each flight. *Offline*

## D. Before and during the trip
- [ ] **D1** Before you go: a to-do list with due dates (foreign cash, eSIM or roaming, mail hold, home security, airport parking). *Offline* — **Yes**
- [ ] **D2** Packing list, reusable from trip to trip. *Offline* — **Yes**
- [ ] **D3** Spending on the trip: what's actually spent each day against a daily budget, separate from bookings. *Offline*
- [ ] **D4** Emergency and local information: embassy, local emergency number, power plugs, tipping, time difference from home. *Offline*
- [ ] **D5** Loyalty numbers: frequent flyer and hotel programmes for each traveller. *Offline*

## E. Sharing and printing
- [ ] **E1** Calendar export: an `.ics` file beside the trip so bookings show in the phone's calendar. *Offline*
- [ ] **E2** Attachments: link tickets and confirmation PDFs (kept in the same Drive folder) to an item, and link them from the phone page. *Offline*
- [x] **E3** Save straight to PDF from Waypoint, without going through a browser. *Offline* — **Yes**, done 2026-10-24
- [ ] **E4** Choose notes to show on the itinerary to share (all notes are left off now). *Offline*

## F. Bigger features
- [ ] **F1** A live phone page: a web app (GitHub Pages, on the iPhone's home screen) that signs in to Google and reads and edits the trip in Drive, with access only to files Waypoint made. Needs a Google Cloud project, set up once. *Online*
- [ ] **F2** Google Drive directly on Linux, through that same project, so rclone isn't needed. *Online*
- [ ] **F3** Travellers and split costs: who each item is for, and who owes whom. *Offline*
- [ ] **F4** Import from a spreadsheet (CSV), for trips planned the old way. *Offline*
- [ ] **F5** Merge two people's changes item by item instead of choosing one version. *Offline*
- [ ] **F6** Copy a past trip as the start of a new one. *Offline*
- [x] **F7** A planning stage: a trip is Planning or Booking, and while it's planning with nothing booked, changing the first day moves the whole trip and its ideas with it. *Offline, Asked* — **Yes**, done 2026-10-26
- [x] **F8** Reverse a trip while planning: the whole trip mirrored end to end, so the last place comes first. Each journey's From and To swap, a stay of four nights stays four nights, and an overnight flight home becomes an overnight flight out. Times are cleared, since a 06:00 departure doesn't mean anything flown the other way. An Undo puts the trip back exactly as it was, times and notes included. *Offline, Asked* — **Yes**, done 2026-11-07
- [x] **F9** Swap two places while planning: pick two stays (Siem Reap and Chiang Mai, say) and they trade places in the route, each taking its own nights and the ideas planned there with it; the journeys either side are re-pointed, and their connection notes flagged to check. Ideas tied to a day of the week (a Saturday market) are flagged when they land on another day. An Undo puts the trip back exactly as it was. *Offline, Asked* — **Yes**, done 2026-11-07
- [x] **F10** Undo and Redo for any change: an edit, a deleted item, a status change, a move of the whole trip. Ctrl+Z and Ctrl+Y (and Undo and Redo buttons), back through everything changed since the trip was opened. An undo is saved like any other change, so it reaches the other computer too. Changes taken in from the other person aren't undone from here. *Offline, Asked* — **Yes**, done 2026-11-07

## G. Parked
- [ ] **G1** Maps (needs map tiles from the internet). *Online*
- [ ] **G2** Reading booking details from confirmation emails. *Online*

## Done

Built from the owner's notes while planning (GitHub issues 2, 4, 6 and 7, and later asks).

- [x] **Z1** Home time on bookings in other time zones, with start and end, on its own line in the itinerary and on the phone page. *Asked* — done 2026-10-23
- [x] **Z2** A home time zone for the trip (Trip details), taken from the computer for new trips. — done 2026-10-23
- [x] **Z3** Address and phone for stays on the itinerary. *Asked* — done 2026-10-23
- [x] **Z4** Itinerary to share: booked items without costs, references or notes, printable to PDF from the browser. *Asked* — done 2026-10-23
- [x] **Z5** No date yet grouped by town, so ideas for one place sit together. *Asked* — done 2026-11-07
- [x] **Z6** Things named for a day of the week ("Saturday Walking Street") flagged when planned for another day. — done 2026-11-07
- [x] **Z7** A File menu: switch trips, rename a trip (its file too), archive it, delete it to the bin. *Asked* — done 2026-12-04
