<h1 align="center">Cadence Innovus - Digital Place and Route Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-6366f1?style=flat" alt="Release 2026"></p>

<p align="center"><i>Cadence Innovus - physical design, place and route, timing closure, digital implementation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cadence Innovus on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">🚀 Windows Installer</h2>

<p align="center">
  <a href="https://andresmukherjee.github.io/cadence-innovus/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Cadence Innovus

Cadence Innovus is a physical design implementation tool from Cadence Design Systems. It handles floorplanning, placement, clock tree synthesis, routing, and timing optimization for digital semiconductor blocks on advanced process nodes.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | 8-core x86-64 | 16-core x86-64 or higher |
| RAM | 32 GB | 128 GB |
| GPU or network | Integrated graphics, 1 Gbps LAN to license server | Discrete GPU, 10 Gbps LAN to license server |
| Storage | 200 GB SSD | 1 TB NVMe SSD |
| Design capacity | Blocks up to 500K instances | Blocks above 1M instances |

## Recipes

### Recipe 1: Import a synthesized netlist and initialize the design

Load a post-synthesis Verilog netlist plus LEF and Liberty files so Innovus has a design database to work on.

1. Launch Innovus and open the Design Import dialog from File > Import Design.
2. Add the Verilog netlist under the Netlist tab, then attach the LEF files for cells and macros.
3. Load the timing libraries (.lib) and the MMMC configuration file if you have one.
4. Click OK, then run `checkDesign -all` in the console to confirm no unresolved references.

**Gotcha:** Liberty corners must match the LEF macro names exactly, or placement will report missing physical views for every cell.

### Recipe 2: Build an initial floorplan and place the I/O pins

Create a core area, place macros, and pin out the block before running placement.

1. Run `floorPlan -site <siteName> -r 1.0 0.7 8 8 8 8` to set core utilization and margins.
2. Use the Floorplan > Edit Pin dialog to assign signal pins along the chosen edges.
3. Drag macros with the Floorplan > Place Macro command, then run `checkFPlan` to catch overlaps.
4. Add power rings and stripes through the Power > Connect Global Nets flow.

**Gotcha:** Pin placement that ignores the timing budget forces long detours during routing, so check the flight-line view before committing the pin order.

### Recipe 3: Run placement and resolve congestion hotspots

Execute standard cell placement and clean up routing congestion early.

1. Run `place_opt_design` from the Place menu or the console.
2. Open the Congestion map under Analysis > Congestion to spot the hottest regions.
3. Apply partial placement blockages or region constraints to spread cells out of the congested area.
4. Re-run placement with `place_opt_design` and confirm the overflow report improves.

**Gotcha:** Congestion fixes that only add blockages can hurt timing, so re-check WNS after each placement iteration.
​
### Recipe 4: Synthesize the clock tree and inspect skew

Build the clock tree and verify insertion delay and skew across the clock domains.

1. Define clock roots with `create_clock` in the MMMC view or read them from the SDC.
2. Run Clock > CCopt Design to build the clock tree.
3. Open the Clock Tree Debugger to view skew, insertion delay, and leaf counts per domain.
4. Tune the CCopt spec file if skew targets are missed, then rebuild.

**Gotcha:** A clock root that crosses a power domain boundary needs an explicit stop point, otherwise CCopt will try to balance across an unbuffered boundary.

### Recipe 5: Route the design and fix DRC violations

Run global and detailed routing, then clear the residual DRC errors.

1. Launch Route > NanoRoute > Route Design to run global and detailed routing.
2. Open the Violation Browser and filter to DRC to list remaining shorts and spacing errors.
3. Use `editDelete` or the Fix DRC dialog to repair simple violations, then run `routeDesign -incremental`.
4. Re-verify with `verify_drc` on the final database.

**Gotcha:** Incremental routing on a nearly full design can reopen previously clean windows, so always rerun the full DRC check after each fix pass.

### Recipe 6: Sign off timing and export the GDSII

Close timing on the routed database and generate the stream file for the foundry.

1. Run Timing > Report Timing with the sign-off MMMC view and write the report to a file.
2. Fix remaining setup or hold paths with `optDesign -postRoute -setup` and `-hold`.
3. Run `streamOut` to write the GDSII, mapping layers from the technology LEF.
4. Save the final database and export a DEF plus the timing report for handoff.

**Gotcha:** Hold fixing after streamOut is meaningless, so complete all `optDesign` passes before generating the GDSII.

## FAQ

### Can Innovus read an existing DEF and resume implementation?

Yes. Use File > Import Design with the DEF tab, attach the same LEF and library set used originally, and the tool rebuilds the database so you can continue from the imported state.

### Where does Innovus store the MMMC view configuration?

The MMMC file is a plain command file loaded at startup or through the MMMC browser. Keep it under version control and reload it whenever libraries change.
​
### How do I compare two routing results for the same block?

Save each database separately, then use the Innovus compare and diff utilities on the routed DEF files to list net and via differences.

### Can I run Innovus in batch mode without the GUI?

Yes. Invoke `innovus -batch` with a Tcl script that opens the design, runs the flow commands, and exits. Reports and the final database are written to the working directory.

## Notes

Cadence and Innovus are trademarks of Cadence Design Systems, Inc. Other product and company names mentioned are the property of their respective owners. Feature availability and tool behavior depend on the installed release and the licensed configuration.

<!-- m:d8f1a9099e -->
