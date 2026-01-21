# PRD — Motor contable para Andalucía (España)

## Contexto
Queremos definir un PRD para un motor contable que soporte cálculos, validaciones
y reporting para operaciones en Andalucía. El caso de uso exacto aún no está
cerrado, así que este documento asume un producto configurable que permita
adaptarse a distintos tipos de empresas y regímenes fiscales.

## Objetivo
Diseñar un sistema que calcule contabilidad y obligaciones fiscales aplicables
en Andalucía, con trazabilidad y auditoría, listo para integrarse en flujos de
facturación, banca y reporting.

## Alcance
- Plan General Contable (PGC) y PGC PYMES como base configurable.
- IVA e impuestos estatales relevantes (IRPF/IS), con extensiones autonómicas.
- Impuestos y tasas autonómicas/municipales relevantes en Andalucía.
- Informes: libro mayor, balances, P&L, modelos fiscales base.

## No alcance
- Asesoría fiscal personalizada ni interpretación jurídica caso a caso.
- Presentación telemática automática ante AEAT/Junta (solo preparación/export).
- Sustitución completa de un ERP si no hay conectores.

## Usuarios objetivo
- PYMES y autónomos con operaciones en Andalucía.
- Gestorías o departamentos contables con alto volumen de facturas.

## Requisitos funcionales (alto nivel)
1. Configurar entidad fiscal: tipo (autónomo/SL/SA), CNAE, régimen IVA/IRPF/IS.
2. Catálogo de impuestos: IVA (general/reducido/superreducido), ITP/AJD,
   tributos autonómicos/municipales (p. ej., tasas locales si aplica).
3. Entrada de datos: facturas emitidas/recibidas, bancos, nóminas, activos.
4. Motor contable: asientos automáticos, periodificación, amortizaciones.
5. Validaciones: coherencia IVA, prorrata, base imponible, redondeos.
6. Reporting: libro mayor, balance de sumas y saldos, P&L, balance.
7. Preparación de modelos: 303/390 (IVA), 130/131 (IRPF), 200 (IS),
   111/115 (retenciones) si aplica por actividad.
8. Auditoría: trazabilidad de cada asiento y origen del dato.

## Requisitos de configuración
- Plan de cuentas editable y plantillas por sector.
- Reglas por provincia/municipio cuando aplique (tasas locales).
- Calendario fiscal parametrizable.
- Multi-moneda opcional (con tipo de cambio).

## Reglas de cálculo (orientativas)
- IVA: cálculo por tipo, prorrata especial si se activa.
- IRPF/IS: retenciones según actividad y naturaleza del gasto/ingreso.
- Amortizaciones: por tipo de activo y vida útil configurada.

## Datos y entidades
- Empresa, centros de coste, proyectos.
- Facturas, líneas, impuestos, contrapartidas.
- Asientos, cuentas, subcuentas.
- Activos, amortizaciones.
- Extractos bancarios, conciliaciones.

## Integraciones
- Importación CSV/Excel para facturas.
- Conectores bancarios (PSD2) opcionales.
- Exportación a AEAT/Junta en formatos estándar.

## Seguridad y cumplimiento
- GDPR: consentimiento, minimización, derecho al olvido.
- Logs de auditoría no editables.
- Backups automáticos y cifrado en reposo.

## Métricas de éxito
- Reducción de tiempo de cierre mensual.
- Reducción de errores en IVA y retenciones.
- Trazabilidad completa de asientos.

## Open questions
- Tipo de entidad y régimen fiscal exactos del caso.
- Volumen mensual de facturas y operaciones.
- Integraciones existentes (ERP, banca, nóminas).
- Requisitos de modelos específicos autonómicos.

## Tasks
- [ ] Definir el caso exacto (tipo de empresa, régimen, volumen y sector).
- [ ] Inventariar impuestos aplicables en Andalucía para el caso.
- [ ] Definir plan de cuentas base y reglas de mapeo.
- [ ] Especificar reglas IVA/IRPF/IS con ejemplos.
- [ ] Diseñar modelo de datos contable (entidades y relaciones).
- [ ] Diseñar flujos de entrada (facturas, bancos, nóminas, activos).
- [ ] Diseñar motor de asientos automáticos y periodificación.
- [ ] Definir reglas de validación y errores frecuentes.
- [ ] Definir reportes mínimos (mayor, balance, P&L, sumas y saldos).
- [ ] Mapear modelos fiscales requeridos (303/390/130/131/111/115/200).
- [ ] Diseñar exportaciones y formatos de intercambio.
- [ ] Definir esquema de auditoría y logs.
- [ ] Definir requisitos de seguridad y retención de datos.
- [ ] Especificar métricas de éxito y KPI operativos.
