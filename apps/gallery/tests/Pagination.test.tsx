import { describe, open, test } from "nsh/test";

const opts = (only: string, platform: "macos" | "ios" = "macos") => ({ platform, width: platform === "ios" ? 375 : 900, height: platform === "ios" ? 815 : 800, host: { params: { only } } });

describe("Pagination", () => {
  test("its demo mounts", async () => {
    const app = await open("./stage.tsx", { host: { params: { demo: "Pagination" } } });
    await app.waitFor("role:button[Next page]");
  });

  test("Next and a page number move the page", async () => {
    const app = await open("./nav.tsx", opts("Pagination"));
    await app.press("role:button[Next page]");
    await app.waitFor("text:page=5");
    await app.press("role:button[Previous page]");
    await app.waitFor("text:page=4");
  });

  test("the keyboard presses Previous", async () => {
    const app = await open("./nav.tsx", opts("Pagination"));
    await app.keyboard.press("tab");
    await app.keyboard.press("enter");
    await app.waitFor("text:page=3");
  });

  test("on a phone the page shows in words between Previous and Next", async () => {
    const app = await open("./nav.tsx", opts("Pagination", "ios"));
    await app.waitFor("text:Page 4");
  });

  test("a page past the end reads as the last page on a phone", async () => {
    const app = await open("./nav.tsx", opts("PageOver", "ios"));
    await app.waitFor("text:Page 3");
    await app.press("role:button[Previous page]");
    await app.waitFor("text:got=page 2");
  });
});
