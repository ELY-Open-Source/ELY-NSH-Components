import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1860 PinnedMessage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1860" } });
  await measure(app, "1860 PinnedMessage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1860 PINNEDMESSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
