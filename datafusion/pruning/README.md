<!---
  Licensed to the Apache Software Foundation (ASF) under one
  or more contributor license agreements.  See the NOTICE file
  distributed with this work for additional information
  regarding copyright ownership.  The ASF licenses this file
  to you under the Apache License, Version 2.0 (the
  "License"); you may not use this file except in compliance
  with the License.  You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

  Unless required by applicable law or agreed to in writing,
  software distributed under the License is distributed on an
  "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
  KIND, either express or implied.  See the License for the
  specific language governing permissions and limitations
  under the License.
-->

# Apache DataFusion Pruning Logic(裁剪逻辑)
Apache DataFusion 是一款基于 Rust 语言开发的可扩展查询执行框架，以 Apache Arrow 作为内存数据格式。

[Apache DataFusion] is an extensible query execution framework, written in Rust, that uses [Apache Arrow] as its in-memory format.

该软件包是 DataFusion 的子模块，内置数据裁剪逻辑：可结合最小值、最大值、空值数量等统计信息对过滤表达式进行分析，
从而判定可直接跳过部分文件或文件中的大片数据区间，无需读取原始数据。

This crate is a submodule of DataFusion that contains pruning logic, to analyze filter expressions with
statistics such as min/max values and null counts, proving files / large subsections of files can be skipped
without reading the actual data.

绝大多数项目应直接使用 datafusion 主包，该主包已统一导出本模块内容。若你的项目已引入 datafusion 主包，则无需再单独引入此子包。

Most projects should use the [`datafusion`] crate directly, which re-exports
this module. If you are already using the [`datafusion`] crate, there is no
reason to use this crate directly in your project as well.

[apache arrow]: https://arrow.apache.org/
[apache datafusion]: https://datafusion.apache.org/
[`datafusion`]: https://crates.io/crates/datafusion
