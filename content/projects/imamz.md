+++
title = "Imamz"
description = "The official app of the Presidency of Religious Affairs at the Two Holy Mosques. I built its back end."
weight = 2

[extra]
local_image = "/projects/imamz.webp"
+++

<a href="https://play.google.com/store/apps/details?id=com.moathemam" target="_blank">Imamz</a> is the official app of the Presidency of Religious Affairs at the Two Holy Mosques in Saudi Arabia. It shows the schedules of the imams and muezzins, follows the adhan and daily recitations, and keeps an archive of sermons and prayers, with updates as they happen.

It’s available on Android and iPhone, with 10K+ downloads on Google Play, where it carries the Government badge.

## My part

I built the app's **back end** while at HAD For Communications & IT:

- a **NestJS** API and **PostgreSQL** database behind the schedules, recitations and sermon archive, with content in **Arabic and English**;
- **live audio and video streaming**;
- **push notifications**;
- an **admin panel** for the Presidency's staff;
- file storage on **S3**;
- deployment as **Docker** containers behind **Traefik**, with **Watchtower** for automatic updates, on Oracle Cloud servers.

The system **passed security audits** by Saudi government authorities and by independent security firms before going live.

## Links

- <a href="https://play.google.com/store/apps/details?id=com.moathemam" target="_blank">Imamz on Google Play</a>
- <a href="https://apps.apple.com/us/app/imamz/id6742852971" target="_blank">Imamz on the App Store</a>
