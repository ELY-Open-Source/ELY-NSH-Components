import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0747 ReplenishmentSuggest: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0747" } });
  await measure(app, "0747 ReplenishmentSuggest mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0747 REPLENISHMENTSUGGEST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
