+++
title = "Cosdata"
description = "An open-source vector database in Rust. I built much of its REST API and helped with its inverted index."
weight = 4

[extra]
local_image = "/projects/cosdata.webp"
+++

<a href="https://github.com/cosdata/cosdata" target="_blank">Cosdata</a> is an open-source vector database and search engine written in **Rust**. It combines dense vector search (HNSW), sparse vectors and full-text search in one system, and has 340+ stars on GitHub.

## My part

I contributed 21 pull requests, most of them to its **RESTful API**:

- the **authentication** module of the API;
- endpoints to create, get and find **collections**;
- endpoints to create, update, delete and **search vectors**;
- **transactions**: create, commit and abort, and creating vectors inside a transaction;
- settings for the **HNSW** index;
- stricter types across the API, and its documentation.

I also helped implement the **inverted index** and integrate **sparse vector search**.

## Links

- <a href="https://github.com/cosdata/cosdata" target="_blank">Cosdata on GitHub</a>
- <a href="https://github.com/cosdata/cosdata/pulls?q=is%3Apr+author%3Amohamedeliwa" target="_blank">My pull requests</a>
