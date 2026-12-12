import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2083 BuffIcons: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2083" } });
  await measure(app, "2083 BuffIcons theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
