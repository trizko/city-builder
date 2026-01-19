# City Builder Game Architecture (Rust/Bevy)

This document describes the software architecture for a fully functioning 3D
single-player city-building game built with Rust and the Bevy engine. The game
runs on desktop platforms and features all the core systems of a classic city
builder: construction, a technology tree for unlocking buildings, resource
production and consumption, a dynamic population simulation, and AI-driven
citizens with behavior trees and pathfinding. The architecture leverages Bevy's
Entity-Component-System (ECS) design for a modular and efficient implementation
[1]. The goal is to provide a clear blueprint for developers to implement each
subsystem in a robust, extensible way.

## Architecture Overview

At a high level, the game consists of multiple interconnected simulation systems
that work in concert to model the city [2]. Key subsystems include:

- World/Map System: manages the city map (terrain grid) and land occupancy by
  structures.
- Building and Construction System: handles placement of buildings, building
  data (e.g., type, cost, capacity), and integration with the tech tree
  (locks/unlocks).
- Technology Tree System: defines a tech tree (research progression) that
  unlocks new building types over time or through player investment.
- Resource Management System: tracks resources (e.g., money, materials, food,
  energy) that buildings produce or consume, including global resource storage
  and distribution logic.
- Population and Housing System: simulates city population growth and housing.
  Population units occupy residential buildings, consume resources, and fulfill
  workforce needs for buildings.
- AI Citizen System: simulates individual citizens (agents) moving and acting in
  the city. Each citizen has AI controlled by a behavior tree (decision-making)
  and uses pathfinding to navigate roads and terrain.
- User Interface: provides building placement tools, resource/population
  overlays, tech tree UI, and other controls to the player.

Each subsystem is implemented as a Bevy plugin or module, encapsulating its
components and systems. The ECS paradigm cleanly separates data and logic:

- Entities represent game objects (buildings, citizens, etc.).
- Components are data attached to entities (such as a building's attributes or a
  citizen's current task).
- Systems are functions that operate on entities with specific components each
  frame [1].

This separation allows high modularity and parallelism in the simulation.

## World and Map System (Land and Tiles)

The game world is represented as a grid-based map (a 2D terrain grid, even
though rendered in 3D). We divide the map into uniform tiles (squares) which can
be empty land, roads, or occupied by buildings. The Map System maintains data
structures to track which tiles are occupied or available for construction. For
example, a tile entity can have components like `Coordinates(x, y)` and an
`Occupied` flag or reference to the occupying building entity. This ensures that
placing a building will mark its footprint tiles as occupied so no other
structure can overlap.

- Coordinates System: use a coordinate system (tile indices or world position
  vectors) to locate buildings and agents. A global `MapGrid` resource may store
  dimensions of the grid and provide lookup functions (for pathfinding or for
  finding nearby vacant land).
- Land Occupation: when a building is constructed, the Building System reserves
  the required tiles. The Map System provides an API to query if a given area is
  free before placement.
- Terrain and Zones: for simplicity, all land is initially usable. This can be
  extended to different terrain types or zoned areas, but core gameplay can
  treat the map as uniformly buildable except where occupied.

This system underpins pathfinding as well: roads and walkable tiles are used by
AI agents to navigate. A road can be represented either as a type of tile or a
separate entity connected in a graph. We assume a grid network for pathfinding,
which simplifies using A* search on tile neighbors for movement.

## Building and Construction System

The Building System manages all city structures that the player can place or
that emerge in the city. Each building is an entity with components describing
its properties and state. Key aspects include:

- Building Data: each building type (e.g., house, farm, power plant, factory) is
  defined with static data: construction cost, size (tile footprint), resource
  production/consumption rates, worker capacity, housing capacity, etc. This
  data can be stored in a resource or loaded from external files (e.g.,
  JSON/RON data assets) for easy tweaking.
- Components: when a building is placed, spawn an entity with components such
  as:
  - `BuildingType` (identifies the template)
  - `Position` (or `Transform`, anchored at the building's location)
  - `OccupiesTiles` (the list of grid tiles it covers)
  - `Production` and `Consumption` (if it produces/consumes resources)
  - `HousingCapacity` or `WorkplaceCapacity` (for residential or commercial
    buildings)
  - Standard Bevy components like `Transform` and `Mesh` for rendering.
- Construction Process: the player selects a building from the UI (unlocked via
  the tech tree) and places it on valid terrain. A system checks placement
  validity (no overlap, within map bounds, sufficient funds/resource). If valid,
  it deducts the construction cost (e.g., money) from resources and spawns the
  building entity. Construction can be instantaneous for now.
- Upgrades and Levels: if the design calls for building upgrades (e.g., a house
  upgrading to a high-rise given certain conditions), this can be handled by
  transforming the entity's type or spawning a new entity. This is an extension
  but supported by the architecture.

The Building System interfaces with other systems: it registers buildings with
Resource Management (so production/consumption can be processed) and with
Population (residential buildings increase housing capacity; workplaces increase
job slots). It can also trigger updates in the Tech Tree System when certain
buildings are constructed (e.g., building a University unlocks new research).

## Technology Tree and Unlocks

To introduce progression, the game uses a Technology Tree (Tech Tree) that
limits access to advanced buildings. The tech tree is a directed acyclic graph
of technologies [4]. Each tech node represents a discovery or advancement (e.g.,
"Power Infrastructure" or "Advanced Agriculture") that unlocks new building
types or upgrades. Tech nodes have prerequisite links to other techs (and no
cycles, ensuring a clear progression order [4]).

Implementation details:

- Data Representation: define the tech tree structure (nodes and prerequisites)
  in data. Use a structured file (e.g., JSON, TOML, or RON) or Rust code. For
  example:

```text
Tech {
  id: "biomass",
  name: "Biomass Energy",
  prerequisites: ["vegetation", "livestock"],
  unlocks: ["Biomass Power Plant"],
}
```

This corresponds to a tech that requires "Vegetation" and "Livestock" techs
first (as in an example where Vegetation and Livestock lead to Biomass) [5].
By loading this into a graph structure at startup, we separate design data from
code (a practice recommended for tech trees [4]).

- Tech Tree Resource: a global `TechTree` resource contains the current state of
  techs (which are unlocked, which are available to research next). Each tech
  entry includes `unlocked` (bool), research cost/time, and list of unlocked
  buildings/benefits.
- Research Mechanism: the game can implement research in various ways. A simple
  approach is time- and cost-based research: the player spends resources and
  after some in-game time the tech unlocks. A TechTree System progresses ongoing
  research each tick and marks tech as completed when done. Alternatively, techs
  could unlock via milestones (population reaching X, building a specific
  structure). The architecture supports either.
- Unlock Effects: when a tech is unlocked, the system enables new building types
  in the Building System. The Building System can query the TechTree before
  allowing construction. For instance, a building prefab might have a
  `required_tech` field and the construction UI greys it out until the tech is
  unlocked.

Using a tech tree ensures guided progression rather than everything available at
start. We treat the tech tree as a game asset that can be modified without
changing code, making it easier to balance and extend.

## Resource Management System

The Resource System tracks all resources in the game and manages production,
consumption, and storage. City builders involve resources like money, materials,
food, energy, goods, etc., which flow through buildings and population.

- Resource Types: define an enum or set of resource types (e.g., Money, Food,
  Wood, Stone, Power, Population). Money represents the city treasury, used for
  construction and maintenance.
- Global Resource Storage: maintain a global inventory of resources (a
  city-wide stockpile). Implement as a resource component (e.g.,
  `CityResources`) containing a `HashMap<ResourceType, f32>` or explicit fields
  for each resource. This works for abstracted, city-wide resources. (If
  location matters, introduce a more complex model later.)
- Production and Consumption: each building that produces or consumes resources
  has corresponding components:
  - Production System: iterates over all entities with `Production` and adds to
    global resource counts each tick.
  - Consumption System: iterates over entities with `Consumption` and deducts
    resources from the global store each tick.
- Resource Balance and Failure: if a required resource is unavailable (e.g.,
  not enough food), mark that entity as unsupplied. Consequences could include
  halting production or reducing citizen happiness. Initially, ensure
  consumption does not drop a resource below zero.
- Resource Chains: the interplay of producers and consumers forms resource
  chains. You can model the economic network as a directed graph where nodes are
  buildings and edges are resource flows [6]. For example:

```text
Wheat Farm -> (Wheat) -> Bakery -> (Bread) -> House consumption
```

These chains should be balanced to avoid shortages or surpluses. The system is
 designed to allow tuning of production rates to achieve balance [7].

- Maintenance and Money: money is handled as a resource. Construction costs
  subtract from Money, and buildings can have an upkeep cost. Revenue can be
  generated via taxes or goods sales. For example, houses consuming goods could
  yield money for the city. In 1849, houses buying resources gave money to the
  player [8].
- Utilities Distribution: for utilities like power or water, track production
  and consumption. For initial scope, assume if total production >= total
  consumption, everyone has power; otherwise there are blackouts. This can be
  refined later with grid-based distribution.

By centralizing resource tracking, the UI can display stats and the game can
perform checks like "is there enough X to build this" or "current consumption vs
production of Y".

## Population and City Population System

The Population System simulates people living in the city and their impact on
resources and space. We handle population on two levels: aggregate city-wide
metrics and individual agents.

### Housing and Population Count

- Residential Buildings: residential buildings provide housing capacity. Each
  building may have `HousingCapacity` (max number of people it can house) and a
  current `Occupants` count. When the city has available housing and positive
  conditions (e.g., jobs, happiness), new citizens move in.
- Global Population: the sum of all occupants defines total population. Maintain
  a global counter in a `CityStats` resource for easy reference (e.g., to unlock
  techs that require a certain population).
- Population Growth: a system handles growth or decline. Each in-game day, if
  there are free housing slots and enough food/jobs, spawn new citizens (fill
  occupancy slots). If unhappy or shortages exist, citizens leave.
- Happiness (optional): introduce a happiness score influenced by factors such
  as food, employment rate, services. High happiness accelerates growth; low
  happiness causes emigration. This adds depth but can be deferred.

### Employment and Workforce

- Workplaces: buildings that require workers have `WorkforceCapacity` (jobs
  available) and an `Employees` count. The Population System matches citizens to
  jobs.
- Employment Balance:
  - If population > jobs, unemployment exists (can decrease happiness).
  - If jobs > population, some jobs are unfilled.
- Job Assignment: a simple approach is to treat employment as aggregate (fill
  jobs up to population count). A more detailed approach assigns each agent a
  job (see AI section).

### Impact on Resources and City

- Consumption: each person increases demand for resources. In this model, it is
  captured by residential consumption components and can scale by actual
  occupants.
- Services Demand: more population increases demand for services (e.g., power,
  water, schools), which can tie into happiness or service coverage systems.
- Land Occupation: population growth leads to more housing, which occupies more
  land. The Map and Building Systems already manage land allocation.

In summary, the Population System keeps citizens, housing, and jobs consistent
and drives immigration/emigration. City builders juggle population growth vs
infrastructure: you want more people for a bigger city and tax income, but those
people will leave if they cannot be supported [2].

## AI Citizen and Behavior System

To bring the city to life, individual citizens are simulated as agents that
move through the city and perform daily routines. Modern city builders often use
an agent-based model where each person is a simulated entity moving around [11].
We adopt this approach, representing citizens as entities with AI behaviors and
pathfinding.

### Citizen Entity and Components

Each citizen is an entity with components such as:

- `Citizen` (marker or basic data like age, ID)
- `Home` (reference to the building entity where they live)
- `Workplace` (reference to their job building, if employed)
- `CurrentTask` or `BehaviorState` (current task or pointer in a behavior tree)
- `Transform` (position in the world)
- `Movement` (speed or a path queue)
- Optional `Needs` or `Happiness` (if simulating individual state)

Agents can be rendered as simple shapes for performance. The main benefit is
realistic traffic and usage patterns.

### Behavior Tree AI

Citizen AI uses a behavior tree (BT), which is a hierarchical state machine for
decision making [12]. Behavior trees allow complex behaviors through composition
of simple tasks [13]. We can use an existing Rust crate (e.g., `ai_behavior`) or
implement a simplified BT.

Example pseudo-BT:

```text
Selector
  Workday Routine (Sequence)
    If time is morning and employed -> go to work
    Work (stay at workplace until work hours end)
    Go home in the evening
  Unemployed or After Work
    If need food -> go to shop/market
    Else if leisure -> wander or go to a park
  Nighttime
    Go home and sleep
  Emergency
    Handle illness or danger
```

Implementation notes:

- A `BehaviorNode` component stores the current node and running state.
- A system ticks each agent's BT each frame or each in-game hour.
- Actions issue commands like "set destination to X" or "consume resource Y".

### Pathfinding and Movement

Every citizen needs to travel from point A to B in a believable way, often
along roads. Pathfinding is a core foundational element of a city builder [15].

- Pathfinding System: supports A* search on a grid of walkable tiles or a graph
  of road nodes. Each road tile or intersection is a node; the algorithm finds
  the shortest path.
- Navigation Graph: derived from the map (road connectivity). When roads change,
  update the graph.
- Movement System: moves agents along their computed paths each tick.

Traffic and congestion can be added later. For now, basic movement and travel
 time are sufficient.

### Time Schedules

A day/night cycle coordinates behaviors (work hours vs home). A `GameTime`
resource tracks time-of-day, and BT conditions depend on it (e.g., 9am -> go to
work). This naturally creates rush hours [16][17].

### Integration with Simulation

AI agents connect to other systems:

- Consumption: agents consume resources indirectly (through their homes or by
  buying from shops). In a simplified model, house consumption already handles
  food needs.
- Workforce: buildings with job slots can reference assigned agent IDs. If an
  agent fails to arrive, a fine-grained simulation could reduce production, but
  that may be deferred for simplicity.

Agent simulation adds immersion ("ant-farm effect" [18]) but introduces
performance concerns. Plan for thousands of agents at most; beyond that, pool
or aggregate agents (e.g., 1 agent represents 10 people) [19].

## User Interface and Controls

The UI is the player's window into these systems and the means to issue
commands:

- Building Placement UI: menu of available building types (filtered by tech
  unlocks). When a type is selected, show a ghost preview on the map and place
  on click (sending a command to the Building System).
- Tech Tree UI: screen/overlay showing the tech graph with locked/unlocked
  nodes. Players select a tech to research if prerequisites are met.
- Resource HUD: display current resource totals and net rates.
- Population Panel: shows population, housing used/available, employment stats,
  and happiness if implemented.
- Time Controls: pause or adjust simulation speed (1x, 2x, 4x). The `GameTime`
  resource respects the speed multiplier.

Bevy UI or an immediate-mode GUI library can be used. The architecture ensures
centralized data so the UI can query it easily.

## Conclusion

This architecture comprises distinct but interconnected modules, each
responsible for a facet of the simulation:

- ECS design in Bevy ensures data (components like `Building`, `Resource`,
  `Citizen`) is separated from systems (logic that processes buildings,
  resources, etc.), promoting a decoupled and efficient implementation [20].
- Tech Tree provides structured progression, modeled as a DAG of technologies
  [4] that unlock content gradually.
- Resources and Economy form the backbone of the challenge: buildings and
  population create a web of production and consumption that the player must
  balance. These can be visualized as graphs of resource flows [6].
- Population and Agents bring life to the city. We simulate population counts
  for macro effects (housing, jobs) and individual agents for micro-level
  realism. Agents use behavior tree AI [12] and pathfinding, resulting in
  emergent traffic patterns and city stories [11].

The design accounts for normal city-builder features (services, policies,
 disasters, etc.) as potential extensions. For instance, a City Services System
(police, fire, healthcare) could provide service coverage and tie into citizen
happiness. The architecture is extensible: new components and systems can plug
into the ECS with minimal impact on existing ones (e.g., adding a `Pollution`
component to factories and a `PollutionSystem` to affect health).

By following this architecture, developers can work on each system in parallel
and ensure the game functions as a cohesive whole. The result is a rich
city-building experience where multiple systems (population, economy,
infrastructure, AI) all interplay, fulfilling the genre's hallmark of managing
"multiple interconnected systems" [2].

## Sources

- Bevy Engine Documentation - Entity-Component-System (ECS) Overview [1][20]
- A Look at the City Builder Genre - GameDeveloper.com [2]
- StackExchange (gamedev) - Implementing a Tech Tree [4]
- Zubek, R. - How to Tune a Simulation Game [3][6][7][8]
- Foust, R. - Metropolisim Dev Diary: Traffic and Pathfinding [14][15][16][17][19]
- ai_behavior Crate Docs [12][13]
- Kalior, A. - The Future of City-Building Games [11]
- Reddit - Agent-based simulation and the "ant-farm effect" [18]

[1] [20] ECS
https://bevy.org/learn/quick-start/getting-started/ecs/

[2] A look at the City Builder Genre
https://www.gamedeveloper.com/design/a-look-at-the-city-builder-genre

[3] [6] [7] [8] How to Tune a Simulation Game
https://www.gamedeveloper.com/design/how-to-tune-a-simulation-game

[4] [5] architecture - Implementing a "tech tree" - Game Development Stack Exchange
https://gamedev.stackexchange.com/questions/25649/implementing-a-tech-tree

[9] [10] City-Building Simulation Game Design Concepts - Gud Prompt
https://gudprompt.com/p/city-building-simulation-game--3000641

[11] The Future of City-Building Games: A Developer-Player Perspective - Radical Elements
https://www.radical-elements.com/minor-epiphanies/the-future-of-city-building-games-a-developer-player-perspective

[12] [13] ai_behavior - Rust
https://docs.rs/piston-ai_behavior/latest/ai_behavior/

[14] [15] [16] [17] [19] Development Diary #3 - Traffic and Pathfinding - Metropolisim
https://metropolisim.com/development-diary-3-traffic-pathfinding/

[18] Cities: Skylines must drop its obsession with 1:1 agent simulation.
https://www.reddit.com/r/CitiesSkylines/comments/1nqvchj/cities_skylines_must_drop_its_obsession_with_11/
