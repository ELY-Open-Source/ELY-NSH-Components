import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1218 EndpointList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1218" } });
  await measure(app, "1218 EndpointList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1218 ENDPOINTLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
