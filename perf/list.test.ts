import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0146 List: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0146" } });
  await measure(app, "0146 List theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);

test("0146 List: the index look, 0147 VirtualList, flings through 100,000 rows", async () => {
  const app = await open("../App.tsx", { storage: { page: "0147" } });
  await app.waitFor("role:list[Patch archive list]");
  await measure(app, "0146 List index scroll 100k", async () => {
    for (let i = 0; i < 3; i++) {
      await app.scroll("role:list[Patch archive list]", 4000);
    }
    for (let i = 0; i < 3; i++) {
      await app.scroll("role:list[Patch archive list]", -4000);
    }
  });
}, 180_000);
