import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1023 ClubDirectory: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1023" } });
  await measure(app, "1023 ClubDirectory mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1023 CLUBDIRECTORY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
