(() => {
  for (const box of document.querySelectorAll(".copy")) {
    const button = box.querySelector("button[data-copied]");
    const value = box.querySelector(".fact");
    if (!button || !value || !navigator.clipboard) continue;
    const label = button.querySelector("[data-label]");
    const idle = label.textContent;
    let timer = 0;
    button.hidden = false;
    button.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(value.textContent.trim());
      } catch {
        return;
      }
      label.textContent = button.dataset.copied;
      clearTimeout(timer);
      timer = setTimeout(() => {
        label.textContent = idle;
      }, 2000);
    });
  }
})();
(() => {
  for (const box of document.querySelectorAll("label.file")) {
    const input = box.querySelector("input[type=file]");
    const name = box.querySelector(".file-name");
    if (!input || !name) continue;
    const idle = name.textContent;
    input.addEventListener("change", () => {
      name.textContent = input.files.length ? input.files[0].name : idle;
    });
  }
})();
(() => {
  const said = document.querySelector(".said[data-field]");
  if (!said) return;
  const input = document.querySelector(`[name="${said.dataset.field}"]`);
  const box = input && input.closest(".field, .fields-line, form");
  if (!box) return;
  for (let d = input.closest("details"); d; d = d.parentElement.closest("details")) d.open = true;
  const line = document.createElement("span");
  line.className = "field-error";
  line.setAttribute("role", "alert");
  const mark = said.querySelector(".ms");
  if (mark) line.append(mark.cloneNode(true));
  line.append(said.querySelector("p").textContent);
  box.classList.add("bad");
  if (box.matches(".field")) box.append(line);
  else input.insertAdjacentElement("afterend", line);
  said.remove();
  input.setAttribute("aria-invalid", "true");
  input.focus();
})();
