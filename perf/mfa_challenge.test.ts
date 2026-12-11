import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1052 MfaChallenge: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1052" } });
  await measure(app, "1052 MfaChallenge mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1052 MFACHALLENGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
