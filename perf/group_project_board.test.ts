import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0966 GroupProjectBoard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0966" } });
  await measure(app, "0966 GroupProjectBoard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
