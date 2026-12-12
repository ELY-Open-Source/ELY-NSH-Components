import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0282 UserCard: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0282" } });
  await measure(app, "0282 UserCard theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
