+++
title = "Al-Mustashar"
description = "The King Salman Global Academy for Arabic Language’s platform for language questions. I built its back end."
weight = 3

[extra]
local_image = "/projects/al-mustashar.webp"
+++

<a href="https://almustashar.ksaa.gov.sa/" target="_blank">Al-Mustashar</a> (The Language Advisor) is a platform of the King Salman Global Academy for Arabic Language. Anyone can send in a question about Arabic; the platform passes it to a language specialist, publishes the answer in its public archive, and emails it to the person who asked.

It has answered more than 12,000 questions.

## My part

I built the platform's **back end** while at HAD For Communications & IT:

- the whole flow, built on a **NestJS** API and **PostgreSQL**: receiving questions, assigning them to specialists, publishing the answers and emailing them to whoever asked;
- **search** across the public archive;
- a **dashboard** for the specialists, with **authentication** and **role-based access** by each specialist's level of expertise;
- file storage on **S3**;
- deployment as **Docker** containers behind **Traefik**, with **Watchtower** for automatic updates, on Oracle Cloud servers.

The system **passed security audits** by Saudi government authorities and by independent security firms before going live.

## Links

- <a href="https://almustashar.ksaa.gov.sa/" target="_blank">almustashar.ksaa.gov.sa</a>
