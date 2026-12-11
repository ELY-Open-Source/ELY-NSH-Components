import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0515 CardFreezeToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0515" } });
  await measure(app, "0515 CardFreezeToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0515 CARDFREEZETOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
