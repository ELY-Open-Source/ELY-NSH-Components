import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1023 ClubDirectory: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1023" } });
  await measure(app, "1023 ClubDirectory theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
