import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0299 StickyHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0299" } });
  await measure(app, "0299 StickyHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0299 STICKYHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
