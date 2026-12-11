import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2503 RadioChannels: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2503" } });
  await measure(app, "2503 RadioChannels mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2503 RADIOCHANNELS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
