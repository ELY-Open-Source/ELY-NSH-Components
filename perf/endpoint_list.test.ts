import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1218 EndpointList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1218" } });
  await measure(app, "1218 EndpointList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
