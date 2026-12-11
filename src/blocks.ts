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
        appendLinked(line, item);
        list.append(line);
      }
      host.append(list);
      continue;
    }
    const paragraph = document.createElement("p");
    appendLinked(paragraph, block.text);
    host.append(paragraph);
  }
}

const LINK = /\[([^\]]+)\]\((https?:\/\/[^)\s]+)\)|https?:\/\/[^\s)]+/g;

function appendLinked(parent: HTMLElement, text: string) {
  let last = 0;
  for (const match of text.matchAll(LINK)) {
    const index = match.index ?? 0;
    if (index > last) {
      parent.append(text.slice(last, index));
    }
    const markdownUrl = match[2];
    if (markdownUrl) {
      parent.append(anchor(markdownUrl, match[1] ?? markdownUrl));
      last = index + match[0].length;
      continue;
    }
    const [url, tail] = trimTail(match[0]);
    parent.append(anchor(url, url));
    if (tail) {
      parent.append(tail);
    }
    last = index + match[0].length;
  }
  if (last < text.length) {
    parent.append(text.slice(last));
  }
}

function trimTail(url: string): [string, string] {
  const tail = url.match(/[.,;:!?]+$/)?.[0] ?? "";
  return [url.slice(0, url.length - tail.length), tail];
}

function anchor(url: string, label: string) {
  const link = document.createElement("a");
  link.href = url;
  link.target = "_blank";
  link.rel = "noopener noreferrer";
  link.textContent = label;
  return link;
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
