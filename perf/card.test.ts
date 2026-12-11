import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0109 Card: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0109" } });
  await measure(app, "0109 Card mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0109 CARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
