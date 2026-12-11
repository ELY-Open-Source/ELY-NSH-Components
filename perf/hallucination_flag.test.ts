import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2600 HallucinationFlag: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2600" } });
  await measure(app, "2600 HallucinationFlag mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2600 HALLUCINATIONFLAG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
