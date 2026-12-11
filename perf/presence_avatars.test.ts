import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0276 PresenceAvatars: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0276" } });
  await measure(app, "0276 PresenceAvatars mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0276 PRESENCEAVATARS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
