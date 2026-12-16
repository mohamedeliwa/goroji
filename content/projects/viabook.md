+++
title = "ViaBook"
description = "A multi-tenant booking platform for businesses. I’m its only engineer and built it end to end."
weight = 1

[extra]
local_image = "/projects/viabook.webp"
+++

<a href="https://viabook.io/" target="_blank">ViaBook</a> is booking infrastructure for growing businesses: appointments, facility rentals and shared resources, managed from one place. Each business sets up its own services and rules, and its customers book on the business's own booking page.

I am ViaBook’s only engineer: I built it end to end, from the database schema to the servers it runs on.

## The booking engine

- A **NestJS** API over a **PostgreSQL** data model for bookings, services, facilities, add-ons, customers, payments and invoices.
- Booking rules each business controls: price, duration, preparation time, when bookings open and close, and how many bookings a facility can take at once.
- Add-ons such as equipment or registration that customers pick while booking.
- **Payments** and invoices, with fees and net revenue for each booking.
- **Redis** across the system: for caching that keeps it fast, for preventing **double bookings** and **double payments**, and for other jobs.

## Multi-tenancy

- Every business gets a **branded booking page** on a subdomain or its own **custom domain**, with its own language, look and booking rules.
- One account can run **several branches and locations**, each with its own services and facilities.
- Team members get **role-based permissions**, so each person sees only what their job needs.

## The dashboard

A **React** dashboard for running the business day to day:

- a live booking calendar with day and week views;
- reservations, payments with fees and net revenue, and invoices;
- customer records with every booking and note;
- analytics for bookings, revenue, new customers and completion rates.

## Infrastructure

- **Docker** services on **Fly.io**.
- The web app on **Vercel**, and DNS and customers' custom domains on **Cloudflare**.
- **GitHub Actions** for CI/CD.

## Links

- <a href="https://viabook.io/" target="_blank">viabook.io</a>
