# 1.学习petgraph库API

- 班级：软件2314班 姓名：周诗涵 学号：2023241384
- `petgraph` 是一个功能丰富的 Rust 图论库，支持构建和操作有向图、无向图、图算法、图遍历等功能。它适用于依赖分析、路径搜索、网络建模等场景。

  ## 一、核心模块概览

  | 模块名         | 功能说明                                                     |
  | -------------- | ------------------------------------------------------------ |
  | `graph`        | 核心数据结构，包括 `Graph`（通用图结构）、`DiGraph`（有向图）、`UnGraph`（无向图）等 |
  | `stable_graph` | 稳定图索引结构，节点/边删除不会导致索引变化                  |
  | `algo`         | 提供算法支持：如最短路径、最小生成树、拓扑排序、强连通分量等 |
  | `visit`        | 图遍历接口，支持 DFS、BFS、自定义遍历器                      |
  | `dot`          | 将图导出为 DOT 格式，方便用 Graphviz 可视化                  |
  | `unionfind`    | 并查集结构，常用于判断连通性、最小生成树算法中               |

  ------

  ## 二、常用图结构与基本操作

  ```rust
  use petgraph::graph::{Graph, NodeIndex};
  use petgraph::Directed;
  
  let mut graph = Graph::<&str, i32, Directed>::new();
  
  // 添加节点
  let a = graph.add_node("A");
  let b = graph.add_node("B");
  
  // 添加边（有向边 A → B）
  graph.add_edge(a, b, 5);
  ```

  ### 节点操作

  - `add_node(data)`：添加节点，返回 `NodeIndex`
  - `remove_node(index)`：删除节点及其所有关联边
  - `node_weight(index)`：获取或修改节点权重（数据）

  ### 边操作

  - `add_edge(a, b, weight)`：添加从 a 到 b 的有向边
  - `remove_edge(edge_index)`：移除边
  - `edge_weight(edge_index)`：获取或修改边权重

  ------

  ## 三、图遍历（Traversal）

  ```rust
  use petgraph::visit::Dfs;
  
  let mut dfs = Dfs::new(&graph, a);
  while let Some(node) = dfs.next(&graph) {
      println!("Visited {:?}", graph[node]);
  }
  ```

  - `Dfs`：深度优先遍历
  - `Bfs`：广度优先遍历
  - `Topo`：拓扑排序
  - `Walker` trait：实现自定义遍历策略

  ------

  ## 四、常用算法模块 `petgraph::algo`

  

  | 算法                 | 函数名                | 说明                               |
  | -------------------- | --------------------- | ---------------------------------- |
  | 最短路径（Dijkstra） | `dijkstra()`          | 计算从起点到所有可达节点的最短路径 |
  | Bellman-Ford         | `bellman_ford()`      | 处理负权图的单源最短路径           |
  | 拓扑排序             | `toposort()`          | 对有向无环图进行拓扑排序           |
  | 强连通分量（SCC）    | `kosaraju_scc()`      | 获取图的所有强连通分量             |
  | 最小生成树（MST）    | `min_spanning_tree()` | 生成无向图的最小生成树             |

  ```rust
  use petgraph::algo::dijkstra;
  
  let paths = dijkstra(&graph, a, None, |e| *e.weight());
  ```

  ------

  ## 五、图可视化：DOT 导出

  ```rust
  use petgraph::dot::{Dot, Config};
  
  println!("{:?}", Dot::with_config(&graph, &[Config::EdgeNoLabel]));
  ```

  可结合 Graphviz 工具渲染生成的 `.dot` 文件。

  ------

  ## 六、稳定图结构 `StableGraph`

  在频繁删除节点或边的应用中建议使用 `StableGraph`，避免索引变化引发错误。

  ```rust
  use petgraph::stable_graph::StableGraph;
  
  let mut stable_graph = StableGraph::<&str, i32>::new();
  let node = stable_graph.add_node("node");
  ```

  ------

  ## 七、其他特性

  - 支持权重为泛型类型
  - 提供 trait 接口如 `GraphBase`、`Data`、`IntoEdges` 等，用于自定义算法和结构扩展
  - 可与 `serde` 配合实现图结构序列化与反序列化

# 2.示例代码阅读与理解

## 示例阅读：`animated_nodes` & `interactive`

## 一、共通组件概览

| 模块                             | 说明                                                         |
| -------------------------------- | ------------------------------------------------------------ |
| `petgraph::StableGraph`          | 稳定图结构，节点/边删除不会改变索引，适合 GUI 操作下动态图结构 |
| `eframe`                         | `egui` 的桌面框架，用于构建本地原生 GUI 应用                 |
| `egui_graphs`                    | `egui` 的图可视化组件，支持图结构渲染、交互与动画            |
| `GraphView` / `DefaultGraphView` | 图视图组件，提供渲染与用户交互接口                           |

------

## 二、animated_nodes 示例详解

### 功能概述：

这个示例构建了一个有向图，**图中节点可以根据其方向（顺时针/逆时针）在拖拽时旋转动画**，并展示在 `egui` GUI 界面中。

### 主结构：

```rust
pub struct AnimatedNodesApp {
    g: Graph<node::NodeData, (), Directed, DefaultIx, NodeShapeAnimated>,
}
```

- `Graph<T, E, Ty, Ix, S>` 是 `egui_graphs` 的图封装类型，基于 `petgraph::StableGraph`。
- 使用自定义节点类型 `NodeShapeAnimated` 来实现**拖动时旋转动画**。

### 图初始化：

```rust
fn generate_graph() -> StableGraph<node::NodeData, ()>
```

创建一个三角结构图，每个节点有一个方向属性 `clockwise: bool`。

### 自定义节点渲染逻辑：

在 `node.rs` 中，核心在于实现 `DisplayNode` trait：

```rust
impl<N: Clone + IsClockwise, ...> DisplayNode<...> for NodeShapeAnimated
```

该 trait 定义了如何：

- 检测点击范围（is_inside）
- 渲染图形（shapes）
- 更新状态（update）

其中动画逻辑位于 `shapes()` 函数中：

```rust
if self.dragged {
    self.angle_rad += rotation_increment;
}
```

- 拖拽时才旋转
- 根据当前时间与上次更新时间计算旋转角度

### 关键视觉控制：

- 图形：旋转后的矩形节点
- 文字：箭头 "↻" or "↺" 表示顺/逆时针

------

## 三、interactive 示例详解

### 功能概述：

创建一个图形用户界面，支持对图中**节点和边的多选、点击、高亮、拖动和缩放**等交互操作，**但没有动画或自定义图形**。

### 主结构：

```rust
pub struct InteractiveApp {
    g: Graph, // 默认图结构：Graph<(), (), Directed>
}
```

- 使用 `DefaultGraphView`，不做任何自定义绘制，依赖默认样式。

### 交互设置：

```rust
.with_interactions(&SettingsInteraction::new()
    .with_dragging_enabled(true)
    .with_node_selection_multi_enabled(true)
    ...
)
```

通过 `SettingsInteraction`、`SettingsStyle` 和 `SettingsNavigation` 三类配置项启用：

- 拖动/缩放（Zoom & Pan）
- 点击选中（支持单选/多选）
- 标签始终显示

### 图结构构建：

```rust
fn generate_graph() -> Graph {
    let mut g = StableGraph::new();
    ...
    Graph::from(&g)
}
```

注意这里 `add_edge(a, b, ())` 会创建多条边，测试多重边在 UI 上的效果。

------

## 四、对比总结

| 特性                       | `animated_nodes`           | `interactive`                                |
| -------------------------- | -------------------------- | -------------------------------------------- |
| 是否自定义节点渲染         | 是，旋转矩形 + 标签        | 否，使用默认样式                             |
| 是否实现 DisplayNode trait | 是（`NodeShapeAnimated`）  | 否                                           |
| 节点是否含数据结构         | 是（`NodeData`）含方向标记 | 否（`()` 空数据）                            |
| 图形交互支持               | 拖动节点触发旋转动画       | 拖动、缩放、点击选中、多选、边选择等交互功能 |
| 使用组件                   | `GraphView`                | `DefaultGraphView`                           |
| 可视反馈                   | 动态旋转角度变化           | 选中高亮等静态反馈                           |

------

## 五、学习要点建议

1. **图结构构造熟练**：
   - 掌握 `petgraph::StableGraph` 创建节点与边的方法。
   - 理解节点索引、边索引稳定性。
2. **egui_graphs 扩展能力**：
   - 如何实现自定义节点表现（实现 `DisplayNode`）
   - 如何设置图形交互行为（`SettingsInteraction`）
3. **GUI 逻辑解耦**：
   - `App` 结构与绘图逻辑解耦
   - `update()` 函数与 `shapes()` 渲染细节独立分离

# 3.基于 petgraph 和 egui 的图可视化实现过程

本项目通过集成 `petgraph` 图结构库与 `egui_graphs` 图形界面组件，实现了一个交互式、有向图可视化系统。实现过程主要包括以下几个步骤：

### （1）图结构构建（Graph Construction）

首先使用 `petgraph::StableGraph` 创建底层图结构。该结构支持节点与边的动态添加，并在节点/边被删除后保持索引不变，适合 GUI 场景下的交互稳定性。

```rust
fn generate_graph() -> StableGraph<(), (), Directed> {
    let mut g = StableGraph::new();

    let a = g.add_node(());
    let b = g.add_node(());
    let c = g.add_node(());
    let d = g.add_node(());
    let e = g.add_node(());

    g.add_edge(a, b, ());
    g.add_edge(a, c, ());
    g.add_edge(b, d, ());
    g.add_edge(c, d, ());
    g.add_edge(d, e, ());
    g.add_edge(e, a, ());

    g
}
```

通过添加多个节点及其有向边，构造了一个包含多个路径与环路的图，用以展示可视化效果和交互功能。

------

### （2）图数据封装与转换（Data Wrapping）

接着，使用 `egui_graphs::Graph::from(&g)` 方法将 `petgraph::StableGraph` 转换为 `egui_graphs::Graph`，以便在图形界面中进行渲染与交互。

```rust
Self { g: Graph::from(&g) }
```

该类型封装了节点位置、选中状态、标签等 GUI 信息，使其可以直接应用于 `egui` 的绘图系统中。

------

### （3）可视化界面构建（UI Construction）

使用 `eframe` 框架构建图形界面，并在 `update` 函数中通过 `DefaultGraphView` 控件将图显示在中央面板中。

```rust
ui.add(
    &mut DefaultGraphView::new(&mut self.g)
        .with_styles(style_settings)
        .with_interactions(interaction_settings)
        .with_navigations(navigation_settings),
);
```

该控件支持自定义三类参数：

- `SettingsInteraction`：配置节点/边的点击、选中、拖动等交互行为。
- `SettingsStyle`：配置标签显示方式、选中样式等视觉效果。
- `SettingsNavigation`：配置缩放与平移操作，增强图浏览体验。

------

### （4）程序入口与运行（Application Launch）

最后，通过 `run_native()` 启动本地 GUI 应用，并将图初始化与界面加载绑定在主函数中：

```rust
fn main() {
    run_native(
        "test",
        NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(BasicApp::new(cc)))),
    )
    .unwrap();
}
```

程序运行后，即可在窗口中看到一个可交互、有缩放与拖动功能的有向图视图。

![run](image\run.png)

------

## 总结

本实现过程以 `petgraph` 为底层图结构，结合 `eframe` 与 `egui_graphs` 实现了结构清晰、交互丰富的图可视化工具。该系统不仅支持图的基本显示，还具备节点/边的交互、高亮、多选、缩放等功能，适合用于教育、算法演示或可视化编辑器开发等场景。

如需进一步增强系统，还可拓展以下功能：

- 节点/边的右键菜单（添加、删除）
- 动态更新图结构
- 自定义节点形状或标签
- 支持加载外部数据文件（如 JSON 格式图）
