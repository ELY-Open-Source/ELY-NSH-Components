import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2064 EmbedBuilder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2064" } });
  await measure(app, "2064 EmbedBuilder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2064 EMBEDBUILDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
