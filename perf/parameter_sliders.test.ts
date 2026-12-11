import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2586 ParameterSliders: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2586" } });
  await measure(app, "2586 ParameterSliders mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2586 PARAMETERSLIDERS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
