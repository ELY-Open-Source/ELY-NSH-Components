import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2351 RoundTripEfficiency: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2351" } });
  await measure(app, "2351 RoundTripEfficiency mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2351 ROUNDTRIPEFFICIENCY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
