import { describe, it, expect, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import React from "react";
import { MemoryRouter } from "react-router-dom";

vi.mock("../src/modulos/index.js", () => ({
  INICIO_MODULOS: [
    {
      id: "modulo-prueba",
      Componente: () => <div data-testid="tarjeta-modulo-prueba">Tarjeta del módulo X</div>,
    },
  ],
  RUTAS_MODULOS: [],
  NAVEGACION_MODULOS: [],
  SESION_REQUERIDA: false,
  MODULOS: [],
}));

import { Inicio } from "../src/App.jsx";

describe("Inicio", () => {
  it("conserva y renderiza las tarjetas de los módulos instalados (INICIO_MODULOS)", () => {
    render(
      <MemoryRouter>
        <Inicio />
      </MemoryRouter>
    );

    expect(screen.getByTestId("tarjeta-modulo-prueba")).toBeDefined();
    expect(screen.getByText("Tarjeta del módulo X")).toBeDefined();
  });
});
