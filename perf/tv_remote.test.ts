import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1513 TvRemote: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1513" } });
  await measure(app, "1513 TvRemote mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1513 TVREMOTE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
