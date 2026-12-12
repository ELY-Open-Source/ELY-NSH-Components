import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0369 KlinePanel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0369" } });
  await measure(app, "0369 KlinePanel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
