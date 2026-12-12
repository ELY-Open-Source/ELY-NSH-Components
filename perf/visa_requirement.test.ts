import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1835 VisaRequirement: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1835" } });
  await measure(app, "1835 VisaRequirement theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
