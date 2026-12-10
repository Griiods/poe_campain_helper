export type Block = { kind: string; text: string; items: string[]; url: string };
export type Page = { title: string; blocks: Block[] };

export function fill(host: HTMLElement, blocks: Block[]) {
  host.replaceChildren();
  for (const block of blocks) {
    if (block.kind === "image") {
      const img = document.createElement("img");
      img.referrerPolicy = "no-referrer";
      img.alt = "";
      img.src = block.url;
      host.append(img);
      continue;
    }
    if (block.kind === "list") {
      const list = document.createElement("ul");
      for (const item of block.items) {
        const line = document.createElement("li");
        line.textContent = item;
        list.append(line);
      }
      host.append(list);
      continue;
    }
    const paragraph = document.createElement("p");
    paragraph.textContent = block.text;
    host.append(paragraph);
  }
}

export function fillPages(host: HTMLElement, pages: Page[]) {
  host.replaceChildren();
  if (pages.length === 0) {
    const empty = document.createElement("p");
    empty.textContent = "Rien dans Général.";
    host.append(empty);
    return;
  }
  for (const page of pages) {
    if (page.title) {
      const title = document.createElement("p");
      title.textContent = page.title;
      host.append(title);
    }
    const body = document.createElement("div");
    fill(body, page.blocks);
    host.append(body);
  }
}
