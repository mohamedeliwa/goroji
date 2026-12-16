// "On this page" (templates/macros/post.html): marks the link of the section being read.
document.addEventListener('DOMContentLoaded', () => {
    const links = [...document.querySelectorAll('.page-toc a')];
    if (!links.length || !('IntersectionObserver' in window)) return;

    const byId = new Map(links.map((a) => [decodeURIComponent(a.hash.slice(1)), a]));
    const headings = [...byId.keys()].map((id) => document.getElementById(id)).filter(Boolean);
    const visible = new Set();

    function mark() {
        // The first heading on screen, else the last one scrolled past.
        let current = headings.find((h) => visible.has(h));
        if (!current) current = headings.filter((h) => h.getBoundingClientRect().top < 0).pop();
        links.forEach((a) => a.removeAttribute('aria-current'));
        if (current) byId.get(current.id).setAttribute('aria-current', 'true');
    }

    const observer = new IntersectionObserver((entries) => {
        entries.forEach((e) => (e.isIntersecting ? visible.add(e.target) : visible.delete(e.target)));
        mark();
    }, { rootMargin: '0px 0px -60% 0px' });
    headings.forEach((h) => observer.observe(h));
});
