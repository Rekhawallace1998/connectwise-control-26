<h1 align="center">Connectwise Control 26 - Remote Monitoring and Management Platform on Windows 10/11</h1>

<p align="center"><i>Connectwise Control 26 is a remote monitoring and management platform built for IT support teams and managed service providers. It combines remote desktop control, patch management, endpoint monitoring and automation scripts in a single Windows console, so technicians can look after many machines without visiting each one in person.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-166534?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Connectwise Control 26 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rekhawallace1998.github.io/connectwise-control-26/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Connectwise Control 26

Connectwise Control 26 is a remote monitoring and management (RMM) platform from Connectwise. Unlike a plain remote desktop tool that only lets you see and control one screen at a time, it also watches endpoint health, tracks patch status and runs scheduled automation across every managed machine. That combination is what separates it from standalone screen-sharing utilities.

The program was built for the day-to-day work of IT support: connecting to a user's Windows 10/11 PC to fix a problem, checking which endpoints are missing security updates, and running scripts on groups of machines at once. It sits alongside your ticketing, antivirus and backup tools, acting as the console that ties remote access, monitoring and patching together. Configuration lives in local policy files and agent settings rather than a separate cloud dashboard.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (23H2 or later) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or better |
| RAM | 4 GB | 8 GB or more |
| Network | 10 Mbps stable connection | 50 Mbps or wired Ethernet |
| Storage | 2 GB free space | 20 GB SSD free space |
| Agent access | Outbound HTTPS on port 443 | Outbound HTTPS with local admin rights |

## What It Does

* Connects to a remote Windows desktop and lets a technician view and control the screen as if sitting in front of it.
* Monitors endpoint health by reporting CPU load, disk space, memory use and service status back to the console.
* Scans managed machines for missing Windows and third-party patches, then deploys approved updates on a schedule.
* Runs automation scripts across one machine or a whole group, such as clearing temp files or restarting a service.
* Organizes endpoints into groups and applies policies so new machines inherit the right settings automatically.
* Records session activity and connection history so support work can be reviewed or audited later.
* Alerts the console when an endpoint goes offline or a monitored threshold is crossed.

## Why It's Useful

When a user calls about a broken application, walking them through settings over the phone is slow and error-prone. Connectwise Control 26 lets you connect to their desktop directly, see the exact error and fix it in a fraction of the time, without leaving your desk.

Keeping a fleet of Windows machines patched is one of the most tedious parts of IT work, and it is also one of the most important. Instead of checking each PC for missing updates by hand, the platform lists what is out of date and pushes the approved patches in a single pass, which closes known security gaps before they cause problems.

Scripts and monitoring round out the picture. Routine chores like clearing caches or restarting a stuck service can be scheduled to run automatically, and health alerts catch a failing disk or a machine that has gone offline before a user reports it. Together these pieces turn reactive firefighting into work that can be planned.

## Getting Started

1. Run the installer on the machine that will host the console, accept the license terms and choose the default installation folder.
2. Launch Connectwise Control 26 and sign in with the account provided by your organization.
3. Open Settings > Network and confirm the outbound HTTPS port is reachable, since agents need it to report in.
4. Click Add Agent, download the agent package and install it on one test Windows PC on your network.
5. Wait for that PC to appear in the Endpoints list, then open a remote control session to confirm the connection works.
6. Open the Patch Management view and run a scan on the test endpoint to verify update reporting.

## Common Tasks

**Take remote control of a user's PC.** Find the endpoint in the Endpoints list, open its context menu and choose Connect. The session opens in a new window where you can view and control the desktop.

**Deploy missing patches to a group.** Open Patch Management, select the group of machines, run a scan and review the results. Approve the updates you want and press Deploy to push them on the next schedule.

**Run a script on several machines at once.** Open the Automation section, pick a saved script and select the target group. Start the run and watch the status column for each endpoint.

**Set an alert for low disk space.** Open Monitoring, create a new threshold on free disk space, and assign it to the relevant endpoint group. The console raises an alert when a machine drops below the value.

## FAQ

### How does the agent communicate with the console?
Agents open outbound HTTPS connections on port 443 to the host, so no inbound firewall rules are usually needed on the endpoint side.

### Can I control several machines in one session?
Yes, a technician can open multiple remote control windows at the same time and switch between them without closing the others.

### Does patch management handle third-party software?
It reports on Windows updates and common third-party applications, and approved items can be deployed on a schedule you set.

### Where are automation scripts stored?
Scripts are saved in the Automation section of the console and can be reused across endpoint groups or triggered on a schedule.

## Notes

Connectwise Control is a trademark of Connectwise, LLC. This page is an independent description of the Windows software and is not affiliated with or endorsed by the vendor. Feature availability and pricing depend on your Connectwise license.