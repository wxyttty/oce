# OCE Retrieval Evaluation

- Date: 2026-12-13
- Service: `http://192.168.8.180:8986`
- Config: `baseline-pg19-pgvector1.0`
- Service build: `unknown`
- Repository: `repos/flask`
- Repository SHA: `22d924701a6ae2e4cd01e9a15bbaf3946094af65`
- Queries: 100
- Source blobs considered: 230
- Upload failures: 0
- Peak process RSS: 49168.0 MB
- Elapsed: 57.8 s
- Scoring: Top-1 (1 pt, ranking ceiling) + nDCG@10 (0..1 pt, result usability)

## Total

| Points / 200 | Top-1 | Mean nDCG@10 | Score % |
|---:|---:|---:|---:|
| 164.78 | 78 / 100 (78.0%) | 0.868 | 82.4% |

- Invalid numbered lines (all queries): 0

## Categories

| Category | Top-1 | Mean nDCG@10 | Points |
|---|---:|---:|---:|
| api_usage | 8 / 10 | 0.913 | 17.13 / 20 |
| architecture_understanding | 7 / 10 | 0.869 | 15.69 / 20 |
| call_chain | 10 / 10 | 0.945 | 19.45 / 20 |
| component_location | 9 / 10 | 0.918 | 18.18 / 20 |
| configuration_lookup | 8 / 10 | 0.892 | 16.92 / 20 |
| cross_language | 4 / 10 | 0.707 | 11.07 / 20 |
| error_handling | 9 / 10 | 0.922 | 18.22 / 20 |
| file_exact_match | 5 / 10 | 0.613 | 11.13 / 20 |
| semantic_feature | 9 / 10 | 0.935 | 18.35 / 20 |
| symbol_location | 9 / 10 | 0.963 | 18.63 / 20 |

## Details

### Q01 (file_exact_match, difficulty 1)
- Query: Flask 项目的 Python 包配置文件在哪里？
- Expected: pyproject.toml
- Top-10: src/flask/config.py, src/flask/app.py, src/flask/sansio/app.py, src/flask/sansio/scaffold.py, tests/test_apps/cliapp/inner1/inner2/flask.py, src/flask/cli.py, tests/test_apps/.flaskenv, src/flask/blueprints.py, src/flask/__main__.py, src/flask/__init__.py
- Top-1: 0 | nDCG@10: 0.000 | Points: 0.00 / 2
- Invalid numbered lines: 0
- Elapsed: 764 ms

### Q02 (file_exact_match, difficulty 1)
- Query: Flask 包的入口模块（定义版本号并导出核心 API）是哪个文件？
- Expected: src/flask/__init__.py
- Top-10: src/flask/sansio/app.py, src/flask/cli.py, src/flask/__init__.py, src/flask/app.py, src/flask/__main__.py, tests/test_apps/cliapp/inner1/inner2/flask.py, src/flask/helpers.py, src/flask/blueprints.py, src/flask/testing.py, src/flask/wrappers.py
- Top-1: 0 | nDCG@10: 0.500 | Points: 0.50 / 2
- Invalid numbered lines: 0
- Elapsed: 785 ms

### Q03 (file_exact_match, difficulty 1)
- Query: Flask 的版本变更历史记录文件在哪里？
- Expected: CHANGES.rst
- Top-10: CHANGES.rst, docs/changes.rst, src/flask/cli.py, src/flask/sansio/README.md, src/flask/app.py, src/flask/helpers.py, src/flask/sansio/app.py, tests/test_apps/.flaskenv, src/flask/ctx.py, src/flask/views.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 722 ms

### Q04 (configuration_lookup, difficulty 2)
- Query: Flask 应用的所有默认配置项（default_config）定义在哪里？
- Expected: src/flask/app.py
- Top-10: src/flask/app.py, src/flask/sansio/app.py, src/flask/config.py, src/flask/__init__.py, src/flask/cli.py, examples/tutorial/flaskr/__init__.py, src/flask/sessions.py, src/flask/logging.py, src/flask/testing.py, src/flask/sansio/scaffold.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 393 ms

### Q05 (configuration_lookup, difficulty 2)
- Query: 从带前缀的环境变量批量加载配置（FLASK_ 开头变量）的实现代码在哪里？
- Expected: src/flask/config.py
- Top-10: src/flask/config.py, src/flask/cli.py, src/flask/sansio/app.py, src/flask/helpers.py, src/flask/app.py, src/flask/testing.py, src/flask/templating.py, src/flask/__init__.py, src/flask/ctx.py, src/flask/sansio/scaffold.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 403 ms

### Q06 (configuration_lookup, difficulty 2)
- Query: 应用实例目录 instance_path 的自动发现逻辑在哪里？
- Expected: src/flask/sansio/app.py
- Top-10: src/flask/sansio/app.py, src/flask/cli.py, src/flask/sansio/scaffold.py, src/flask/app.py, src/flask/helpers.py, src/flask/templating.py, src/flask/config.py, examples/tutorial/flaskr/__init__.py, src/flask/debughelpers.py, src/flask/globals.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 762 ms

### Q07 (configuration_lookup, difficulty 2)
- Query: SECRET_KEY 轮换密钥（SECRET_KEY_FALLBACKS）在哪里读取并用于签名？
- Expected: src/flask/sessions.py
- Top-10: src/flask/sessions.py, src/flask/sansio/app.py, tests/test_basic.py, docs/config.rst, docs/web-security.rst, src/flask/signals.py, src/flask/config.py, src/flask/ctx.py, docs/signals.rst, tests/test_reqctx.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 417 ms

### Q08 (semantic_feature, difficulty 3)
- Query: session 的签名序列化器（URLSafeTimedSerializer）是怎么创建的？
- Expected: src/flask/sessions.py
- Top-10: src/flask/sessions.py, src/flask/sansio/app.py, src/flask/json/tag.py, src/flask/app.py, src/flask/ctx.py, examples/tutorial/flaskr/auth.py, src/flask/testing.py, src/flask/json/provider.py, src/flask/json/__init__.py, src/flask/helpers.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 734 ms

### Q09 (semantic_feature, difficulty 3)
- Query: session 数据里 datetime、tuple 等非 JSON 类型是怎么编码进 cookie 的？
- Expected: src/flask/json/tag.py
- Top-10: src/flask/json/tag.py, src/flask/sessions.py, src/flask/json/provider.py, src/flask/sansio/app.py, src/flask/json/__init__.py, src/flask/app.py, src/flask/wrappers.py, src/flask/testing.py, src/flask/ctx.py, src/flask/typing.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 767 ms

### Q10 (semantic_feature, difficulty 3)
- Query: 模板加载时如何在应用和多个蓝图之间分发查找？
- Expected: src/flask/templating.py
- Top-10: src/flask/templating.py, src/flask/debughelpers.py, src/flask/sansio/blueprints.py, src/flask/sansio/app.py, src/flask/blueprints.py, src/flask/sansio/scaffold.py, src/flask/wrappers.py, src/flask/helpers.py, src/flask/app.py, src/flask/__init__.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 744 ms

### Q11 (semantic_feature, difficulty 3)
- Query: after_this_request（请求结束后的延迟回调注册）是怎么实现的？
- Expected: src/flask/ctx.py
- Top-10: src/flask/ctx.py, src/flask/sansio/scaffold.py, src/flask/app.py, src/flask/sansio/blueprints.py, src/flask/sansio/app.py, src/flask/typing.py, src/flask/globals.py, src/flask/helpers.py, src/flask/sessions.py, src/flask/cli.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 722 ms

### Q12 (semantic_feature, difficulty 2)
- Query: 模板渲染时自动注入 request、session、config、g 这些变量的机制在哪里？
- Expected: src/flask/app.py, src/flask/templating.py
- Top-10: src/flask/templating.py, src/flask/app.py, src/flask/globals.py, src/flask/sansio/scaffold.py, src/flask/ctx.py, src/flask/sansio/blueprints.py, src/flask/sessions.py, src/flask/__init__.py, src/flask/sansio/app.py, src/flask/helpers.py
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 727 ms

### Q13 (semantic_feature, difficulty 3)
- Query: 流式渲染模板时怎么保持请求上下文在生成器存活期间不释放？
- Expected: src/flask/templating.py, src/flask/helpers.py
- Top-10: src/flask/helpers.py, src/flask/templating.py, src/flask/app.py, src/flask/ctx.py, src/flask/testing.py, src/flask/globals.py, src/flask/sansio/scaffold.py, src/flask/sansio/app.py, src/flask/sansio/blueprints.py, src/flask/sessions.py
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 386 ms

### Q14 (api_usage, difficulty 2)
- Query: app.route 装饰器是怎么把路由注册进 url_map 的？
- Expected: src/flask/sansio/scaffold.py, src/flask/sansio/app.py
- Top-10: src/flask/sansio/scaffold.py, src/flask/sansio/app.py, src/flask/sansio/blueprints.py, src/flask/app.py, src/flask/views.py, src/flask/cli.py, src/flask/helpers.py, src/flask/wrappers.py, src/flask/ctx.py, src/flask/typing.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 824 ms

### Q15 (api_usage, difficulty 2)
- Query: 注册错误处理函数的 errorhandler 装饰器及其底层实现？
- Expected: src/flask/sansio/scaffold.py
- Top-10: src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/sansio/app.py, src/flask/app.py, src/flask/typing.py, src/flask/cli.py, src/flask/ctx.py, src/flask/helpers.py, src/flask/debughelpers.py, src/flask/globals.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 735 ms

### Q16 (api_usage, difficulty 2)
- Query: 类视图（View / MethodView）是怎么通过 as_view 转成可注册视图函数的？
- Expected: src/flask/views.py
- Top-10: src/flask/views.py, src/flask/sansio/scaffold.py, src/flask/app.py, src/flask/sansio/app.py, src/flask/sansio/blueprints.py, src/flask/typing.py, src/flask/helpers.py, src/flask/cli.py, src/flask/ctx.py, src/flask/wrappers.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 768 ms

### Q17 (api_usage, difficulty 2)
- Query: jsonify 是怎么生成 JSON 响应对象的？
- Expected: src/flask/json/__init__.py, src/flask/json/provider.py
- Top-10: src/flask/json/__init__.py, src/flask/json/provider.py, src/flask/app.py, src/flask/wrappers.py, src/flask/sansio/app.py, src/flask/json/tag.py, src/flask/testing.py, src/flask/helpers.py, src/flask/__init__.py, src/flask/typing.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 731 ms

### Q18 (component_location, difficulty 1)
- Query: JSON 序列化相关功能分布在哪些文件？
- Expected: src/flask/json/__init__.py, src/flask/json/provider.py, src/flask/json/tag.py
- Top-10: src/flask/json/provider.py, src/flask/json/__init__.py, src/flask/json/tag.py, src/flask/testing.py, src/flask/sessions.py, src/flask/sansio/app.py, .editorconfig, src/flask/app.py, src/flask/sansio/README.md, src/flask/__init__.py
- Top-1: 1 | nDCG@10: 0.882 | Points: 1.88 / 2
- Invalid numbered lines: 0
- Elapsed: 705 ms

### Q19 (component_location, difficulty 1)
- Query: flask run / flask shell / flask routes 这些内置 CLI 命令的实现文件？
- Expected: src/flask/cli.py
- Top-10: src/flask/cli.py, src/flask/__main__.py, src/flask/app.py, src/flask/testing.py, src/flask/sansio/app.py, src/flask/__init__.py, src/flask/sansio/scaffold.py, src/flask/blueprints.py, src/flask/sansio/blueprints.py, examples/tutorial/flaskr/__init__.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 772 ms

### Q20 (component_location, difficulty 1)
- Query: 测试客户端（test_client / FlaskClient / session_transaction）的实现在哪里？
- Expected: src/flask/testing.py, src/flask/app.py
- Top-10: src/flask/testing.py, src/flask/app.py, src/flask/sansio/app.py, src/flask/ctx.py, src/flask/sessions.py, src/flask/globals.py, tests/test_testing.py, tests/test_basic.py, tests/test_helpers.py, tests/test_session_interface.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 750 ms

### Q21 (component_location, difficulty 1)
- Query: Flask 日志系统的默认 handler 和 wsgi.errors 流绑定逻辑在哪里？
- Expected: src/flask/logging.py
- Top-10: src/flask/logging.py, docs/logging.rst, src/flask/sansio/app.py, tests/test_logging.py, src/flask/app.py, src/flask/cli.py, src/flask/ctx.py, docs/deploying/mod_wsgi.rst, src/flask/wrappers.py, src/flask/debughelpers.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 801 ms

### Q22 (architecture_understanding, difficulty 3)
- Query: Flask 和 Blueprint 共同继承的 Scaffold 基类定义在哪里？
- Expected: src/flask/sansio/scaffold.py, src/flask/sansio/app.py, src/flask/sansio/blueprints.py
- Top-10: src/flask/sansio/blueprints.py, src/flask/sansio/scaffold.py, src/flask/blueprints.py, src/flask/sansio/app.py, docs/blueprints.rst, src/flask/templating.py, tests/test_apps/blueprintapp/apps/admin/__init__.py, tests/test_apps/blueprintapp/__init__.py, tests/test_blueprints.py, src/flask/wrappers.py
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 785 ms

### Q23 (architecture_understanding, difficulty 3)
- Query: Flask 的 sansio（与 WSGI 无关）抽象层和完整实现层是怎么分工的？
- Expected: src/flask/sansio/app.py, src/flask/app.py
- Top-10: src/flask/sansio/README.md, src/flask/app.py, src/flask/sansio/app.py, src/flask/cli.py, src/flask/sansio/scaffold.py, README.md, src/flask/ctx.py, src/flask/wrappers.py, src/flask/__init__.py, src/flask/testing.py
- Top-1: 0 | nDCG@10: 0.620 | Points: 0.62 / 2
- Invalid numbered lines: 0
- Elapsed: 385 ms

### Q24 (architecture_understanding, difficulty 3)
- Query: 蓝图注册到应用时，record 记录的延迟函数（deferred functions）是怎么被逐个调用的？
- Expected: src/flask/sansio/blueprints.py, src/flask/sansio/app.py
- Top-10: src/flask/sansio/blueprints.py, src/flask/sansio/scaffold.py, src/flask/sansio/app.py, src/flask/app.py, src/flask/blueprints.py, src/flask/typing.py, src/flask/wrappers.py, src/flask/ctx.py, src/flask/views.py, src/flask/templating.py
- Top-1: 1 | nDCG@10: 0.950 | Points: 1.95 / 2
- Invalid numbered lines: 0
- Elapsed: 729 ms

### Q25 (cross_language, difficulty 2)
- Query: 官方示例里前端 JS 交互（fetch / XHR / jQuery）的示例代码在哪里？
- Expected: examples/javascript/js_example/views.py, examples/javascript/js_example/templates/fetch.html, examples/javascript/js_example/templates/xhr.html, examples/javascript/js_example/templates/jquery.html
- Top-10: examples/javascript/README.rst, examples/javascript/js_example/templates/xhr.html, examples/javascript/js_example/templates/fetch.html, examples/javascript/js_example/templates/base.html, examples/javascript/js_example/views.py, examples/javascript/js_example/templates/jquery.html, examples/javascript/pyproject.toml, examples/javascript/js_example/__init__.py, examples/celery/src/task_app/templates/index.html, examples/celery/README.md
- Top-1: 0 | nDCG@10: 0.635 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 735 ms

### Q26 (cross_language, difficulty 1)
- Query: 测试用的静态 HTML 页面文件在哪里？
- Expected: tests/static/index.html
- Top-10: tests/static/index.html, tests/test_apps/subdomaintestmodule/static/hello.txt, tests/test_apps/blueprintapp/apps/admin/static/test.txt, tests/static/config.json, tests/test_apps/blueprintapp/apps/admin/static/css/test.css, tests/test_apps/blueprintapp/apps/frontend/templates/frontend/index.html, examples/javascript/tests/conftest.py, examples/javascript/tests/test_js_example.py, tests/templates/simple_template.html, tests/test_apps/blueprintapp/apps/admin/templates/admin/index.html
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 812 ms

### Q27 (cross_language, difficulty 1)
- Query: 测试用的 Jinja 模板文件放在哪个目录？
- Expected: tests/templates/simple_template.html, tests/templates/escaping_template.html
- Top-10: tests/test_templating.py, tests/templates/simple_template.html, tests/templates/context_template.html, examples/javascript/tests/test_js_example.py, examples/javascript/tests/conftest.py, tests/test_apps/blueprintapp/apps/admin/static/test.txt, tests/test_apps/blueprintapp/apps/frontend/templates/frontend/index.html, tests/templates/template_test.html, tests/test_apps/blueprintapp/apps/admin/templates/admin/index.html, tests/test_apps/helloworld/wsgi.py
- Top-1: 0 | nDCG@10: 0.480 | Points: 0.48 / 2
- Invalid numbered lines: 0
- Elapsed: 756 ms

### Q28 (error_handling, difficulty 3)
- Query: 视图抛出的用户异常（HTTPException 等）是怎么分发到对应错误处理器的？
- Expected: src/flask/app.py
- Top-10: src/flask/app.py, src/flask/sansio/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/helpers.py, src/flask/wrappers.py, src/flask/views.py, src/flask/typing.py, src/flask/debughelpers.py, src/flask/ctx.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 767 ms

### Q29 (error_handling, difficulty 3)
- Query: 没有对应处理器时，未处理异常是怎么转成 500 InternalServerError 的？
- Expected: src/flask/app.py
- Top-10: src/flask/app.py, src/flask/sansio/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/helpers.py, src/flask/wrappers.py, src/flask/debughelpers.py, src/flask/typing.py, src/flask/ctx.py, src/flask/templating.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 740 ms

### Q30 (error_handling, difficulty 3)
- Query: 错误处理器按 blueprint 到 app 的查找顺序逻辑在哪里？
- Expected: src/flask/sansio/app.py
- Top-10: src/flask/sansio/app.py, src/flask/sansio/blueprints.py, src/flask/debughelpers.py, src/flask/templating.py, src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/wrappers.py, src/flask/cli.py, src/flask/blueprints.py, src/flask/helpers.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 426 ms

### Q31 (call_chain, difficulty 3)
- Query: 一次 HTTP 请求从 WSGI 入口到视图函数执行完毕的完整处理链由哪些方法组成？
- Expected: src/flask/app.py, src/flask/ctx.py
- Top-10: src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/ctx.py, src/flask/views.py, src/flask/wrappers.py, src/flask/sansio/blueprints.py, src/flask/sansio/app.py, src/flask/cli.py, src/flask/testing.py, src/flask/globals.py
- Top-1: 1 | nDCG@10: 0.950 | Points: 1.95 / 2
- Invalid numbered lines: 0
- Elapsed: 764 ms

### Q32 (call_chain, difficulty 2)
- Query: before_request 钩子是在请求处理的哪个环节被调用的？
- Expected: src/flask/app.py
- Top-10: src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/ctx.py, src/flask/wrappers.py, src/flask/sessions.py, src/flask/templating.py, src/flask/globals.py, src/flask/sansio/app.py, src/flask/typing.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 730 ms

### Q33 (call_chain, difficulty 3)
- Query: after_request 后处理函数和 session 写回 cookie 的完整调用链？
- Expected: src/flask/app.py, src/flask/sessions.py
- Top-10: src/flask/sessions.py, src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/ctx.py, src/flask/testing.py, src/flask/globals.py, src/flask/helpers.py, src/flask/sansio/app.py, src/flask/templating.py, examples/tutorial/flaskr/auth.py
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 383 ms

### Q34 (call_chain, difficulty 3)
- Query: 请求上下文 push 时 session 是怎么被打开并绑定的？
- Expected: src/flask/ctx.py, src/flask/sessions.py
- Top-10: src/flask/ctx.py, src/flask/sessions.py, src/flask/testing.py, src/flask/app.py, src/flask/globals.py, src/flask/templating.py, src/flask/sansio/app.py, src/flask/helpers.py, src/flask/cli.py, src/flask/sansio/scaffold.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 735 ms

### Q35 (call_chain, difficulty 3)
- Query: 请求结束时 teardown_request 和 teardown_appcontext 的清理流程？
- Expected: src/flask/app.py, src/flask/ctx.py
- Top-10: src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/app.py, src/flask/ctx.py, src/flask/sansio/blueprints.py, src/flask/testing.py, src/flask/globals.py, src/flask/helpers.py, src/flask/cli.py, src/flask/templating.py
- Top-1: 1 | nDCG@10: 0.924 | Points: 1.92 / 2
- Invalid numbered lines: 0
- Elapsed: 722 ms

### Q36 (call_chain, difficulty 2)
- Query: register_blueprint 到 blueprint.register 的注册链路是怎么走的？
- Expected: src/flask/sansio/app.py, src/flask/sansio/blueprints.py
- Top-10: src/flask/sansio/blueprints.py, src/flask/sansio/app.py, src/flask/wrappers.py, src/flask/sansio/scaffold.py, src/flask/blueprints.py, src/flask/app.py, src/flask/templating.py, examples/tutorial/flaskr/__init__.py, src/flask/typing.py, src/flask/helpers.py
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 411 ms

### Q37 (call_chain, difficulty 2)
- Query: url_for 从工具函数到最终生成 URL 的完整调用链？
- Expected: src/flask/helpers.py, src/flask/app.py
- Top-10: src/flask/app.py, src/flask/helpers.py, src/flask/sansio/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/wrappers.py, src/flask/__init__.py, src/flask/testing.py, src/flask/views.py, src/flask/cli.py
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 751 ms

### Q38 (call_chain, difficulty 2)
- Query: render_template 从取模板到渲染完成的调用链？
- Expected: src/flask/templating.py, src/flask/app.py
- Top-10: src/flask/templating.py, src/flask/app.py, src/flask/__init__.py, src/flask/sansio/scaffold.py, src/flask/debughelpers.py, src/flask/sansio/app.py, src/flask/helpers.py, src/flask/sansio/blueprints.py, src/flask/signals.py, src/flask/globals.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 797 ms

### Q39 (call_chain, difficulty 3)
- Query: flask run 命令是怎么通过 FLASK_APP 定位并加载应用的？
- Expected: src/flask/cli.py
- Top-10: src/flask/cli.py, src/flask/app.py, src/flask/sansio/app.py, src/flask/__main__.py, src/flask/testing.py, src/flask/globals.py, src/flask/config.py, src/flask/ctx.py, examples/tutorial/flaskr/__init__.py, src/flask/helpers.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 768 ms

### Q40 (call_chain, difficulty 2)
- Query: 视图函数抛出异常后，full_dispatch_request 是怎么接住并转交异常处理的？
- Expected: src/flask/app.py
- Top-10: src/flask/app.py, src/flask/sansio/app.py, src/flask/sansio/blueprints.py, src/flask/sansio/scaffold.py, src/flask/wrappers.py, src/flask/helpers.py, src/flask/ctx.py, src/flask/cli.py, src/flask/views.py, src/flask/globals.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 761 ms

### Q41 (symbol_location, difficulty 1)
- Query: Flask 应用主类（Flask）定义在哪个文件？
- Expected: src/flask/app.py
- Top-10: src/flask/__main__.py, src/flask/app.py, src/flask/sansio/app.py, src/flask/cli.py, tests/test_apps/cliapp/inner1/inner2/flask.py, src/flask/__init__.py, src/flask/globals.py, src/flask/blueprints.py, src/flask/ctx.py, src/flask/sansio/scaffold.py
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 801 ms

### Q42 (symbol_location, difficulty 1)
- Query: Request 请求类（含 endpoint / blueprint 属性）定义在哪个文件？
- Expected: src/flask/wrappers.py
- Top-10: src/flask/wrappers.py, src/flask/sansio/blueprints.py, tests/test_blueprints.py, src/flask/blueprints.py, docs/reqcontext.rst, docs/blueprints.rst, tests/test_reqctx.py, tests/test_request.py, tests/test_apps/blueprintapp/apps/frontend/__init__.py, tests/test_apps/blueprintapp/apps/admin/__init__.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 413 ms

### Q43 (symbol_location, difficulty 2)
- Query: ConfigAttribute（把属性转发到配置字典的描述符）实现？
- Expected: src/flask/config.py
- Top-10: src/flask/config.py, src/flask/sansio/app.py, src/flask/ctx.py, src/flask/__init__.py, src/flask/json/tag.py, src/flask/sessions.py, src/flask/helpers.py, src/flask/app.py, src/flask/templating.py, src/flask/views.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 753 ms

### Q44 (symbol_location, difficulty 1)
- Query: MethodView（按 HTTP 方法自动分发）类定义在哪个文件？
- Expected: src/flask/views.py
- Top-10: src/flask/views.py, src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/app.py, src/flask/wrappers.py, src/flask/sansio/blueprints.py, src/flask/__init__.py, src/flask/ctx.py, src/flask/typing.py, src/flask/blueprints.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 749 ms

### Q45 (symbol_location, difficulty 2)
- Query: 默认的 session 接口 SecureCookieSessionInterface 定义在哪里？
- Expected: src/flask/sessions.py
- Top-10: src/flask/sessions.py, src/flask/app.py, src/flask/sansio/app.py, src/flask/ctx.py, src/flask/testing.py, src/flask/json/tag.py, src/flask/globals.py, src/flask/wrappers.py, examples/tutorial/flaskr/auth.py, src/flask/helpers.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 377 ms

### Q46 (symbol_location, difficulty 2)
- Query: RequestContext（请求上下文）类定义在哪个文件？
- Expected: src/flask/ctx.py
- Top-10: src/flask/ctx.py, src/flask/app.py, src/flask/globals.py, src/flask/templating.py, src/flask/wrappers.py, src/flask/sessions.py, src/flask/helpers.py, src/flask/testing.py, src/flask/sansio/scaffold.py, src/flask/sansio/app.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 739 ms

### Q47 (symbol_location, difficulty 2)
- Query: flask CLI 的根命令组 FlaskGroup 定义在哪里？
- Expected: src/flask/cli.py
- Top-10: src/flask/cli.py, src/flask/testing.py, src/flask/sansio/blueprints.py, src/flask/app.py, src/flask/__main__.py, src/flask/blueprints.py, src/flask/sansio/scaffold.py, src/flask/sansio/app.py, src/flask/__init__.py, README.md
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 729 ms

### Q48 (symbol_location, difficulty 1)
- Query: current_app / request / session / g 这些全局代理对象定义在哪个文件？
- Expected: src/flask/globals.py
- Top-10: src/flask/globals.py, src/flask/app.py, src/flask/templating.py, src/flask/__init__.py, src/flask/ctx.py, src/flask/helpers.py, src/flask/sansio/app.py, src/flask/sessions.py, src/flask/sansio/blueprints.py, src/flask/cli.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 754 ms

### Q49 (symbol_location, difficulty 2)
- Query: JSONProvider（可插拔 JSON 序列化接口）定义在哪里？
- Expected: src/flask/json/provider.py
- Top-10: src/flask/json/provider.py, tests/test_json.py, src/flask/json/__init__.py, src/flask/json/tag.py, tests/test_json_tag.py, src/flask/sansio/app.py, docs/patterns/javascript.rst, tests/static/config.json, docs/patterns/jquery.rst, .devcontainer/devcontainer.json
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 767 ms

### Q50 (symbol_location, difficulty 2)
- Query: send_file / send_from_directory 文件下载工具函数定义在哪个文件？
- Expected: src/flask/helpers.py
- Top-10: src/flask/helpers.py, src/flask/app.py, src/flask/__init__.py, src/flask/blueprints.py, src/flask/sansio/app.py, src/flask/sansio/scaffold.py, src/flask/debughelpers.py, src/flask/cli.py, src/flask/templating.py, src/flask/sansio/README.md
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 398 ms

### Q51 (file_exact_match, difficulty 1)
- Query: 项目顶层的 README 说明文件是哪个？
- Expected: README.md
- Top-10: README.md, docs/tutorial/install.rst, pyproject.toml, examples/tutorial/pyproject.toml, .readthedocs.yaml, docs/index.rst, CHANGES.rst, docs/contributing.rst, examples/javascript/pyproject.toml, examples/tutorial/README.rst
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 832 ms

### Q52 (file_exact_match, difficulty 1)
- Query: 声明开源许可证的文件在哪里？
- Expected: LICENSE.txt
- Top-10: docs/license.rst, LICENSE.txt, .editorconfig, README.md, pyproject.toml, tests/test_apps/cliapp/message.txt, src/flask/sansio/README.md, examples/javascript/pyproject.toml, .github/workflows/lock.yaml, tests/static/config.toml
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 803 ms

### Q53 (file_exact_match, difficulty 2)
- Query: 运行单元测试套件的 GitHub Actions 工作流文件是哪个？
- Expected: .github/workflows/tests.yaml
- Top-10: .github/workflows/tests.yaml, pyproject.toml, .github/workflows/pre-commit.yaml, .github/workflows/publish.yaml, src/flask/testing.py, examples/tutorial/pyproject.toml, src/flask/app.py, .readthedocs.yaml, src/flask/sansio/scaffold.py, src/flask/sansio/app.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 388 ms

### Q54 (file_exact_match, difficulty 2)
- Query: 构建文档站点的 Sphinx 配置文件在哪里？
- Expected: docs/conf.py
- Top-10: docs/conf.py, docs/Makefile, .readthedocs.yaml, docs/config.rst, docs/index.rst, docs/tutorial/install.rst, docs/patterns/singlepageapplications.rst, docs/extensiondev.rst, docs/deploying/nginx.rst, docs/make.bat
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 480 ms

### Q55 (file_exact_match, difficulty 2)
- Query: 教程示例 flaskr 应用的数据库表结构定义文件是哪个？
- Expected: examples/tutorial/flaskr/schema.sql
- Top-10: examples/tutorial/flaskr/schema.sql, examples/tutorial/flaskr/db.py, docs/tutorial/database.rst, examples/tutorial/flaskr/__init__.py, docs/patterns/sqlalchemy.rst, examples/tutorial/flaskr/blog.py, examples/tutorial/tests/test_db.py, examples/tutorial/flaskr/auth.py, examples/tutorial/flaskr/templates/base.html, examples/tutorial/flaskr/templates/auth/register.html
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 431 ms

### Q56 (file_exact_match, difficulty 3)
- Query: 标记 src/flask 为带类型信息分发包的 PEP 561 文件是哪个？
- Expected: src/flask/py.typed
- Top-10: src/flask/blueprints.py, src/flask/sansio/app.py, src/flask/app.py, src/flask/typing.py, src/flask/cli.py, src/flask/wrappers.py, src/flask/__init__.py, src/flask/sansio/README.md, tests/test_apps/cliapp/inner1/inner2/flask.py, src/flask/helpers.py
- Top-1: 0 | nDCG@10: 0.000 | Points: 0.00 / 2
- Invalid numbered lines: 0
- Elapsed: 441 ms

### Q57 (file_exact_match, difficulty 2)
- Query: 锁定依赖精确版本的锁文件在哪里？
- Expected: uv.lock
- Top-10: pyproject.toml, .github/workflows/lock.yaml, .pre-commit-config.yaml, CHANGES.rst, examples/celery/requirements.txt, .github/workflows/pre-commit.yaml, examples/tutorial/pyproject.toml, .readthedocs.yaml, LICENSE.txt, .github/workflows/publish.yaml
- Top-1: 0 | nDCG@10: 0.000 | Points: 0.00 / 2
- Invalid numbered lines: 0
- Elapsed: 774 ms

### Q58 (configuration_lookup, difficulty 2)
- Query: 从独立 Python 文件加载配置（`from_pyfile`）的方法定义在哪里？
- Expected: src/flask/config.py
- Top-10: src/flask/config.py, src/flask/sansio/app.py, src/flask/cli.py, src/flask/json/__init__.py, src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/__init__.py, src/flask/blueprints.py, src/flask/sansio/blueprints.py, src/flask/ctx.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 770 ms

### Q59 (configuration_lookup, difficulty 2)
- Query: 从一个对象/模块的大写属性加载配置（`from_object`）实现在哪里？
- Expected: src/flask/config.py
- Top-10: src/flask/config.py, src/flask/sansio/app.py, src/flask/cli.py, src/flask/app.py, src/flask/ctx.py, src/flask/__init__.py, src/flask/sansio/blueprints.py, src/flask/sansio/scaffold.py, src/flask/templating.py, src/flask/debughelpers.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 388 ms

### Q60 (configuration_lookup, difficulty 1)
- Query: Flask 的 `Config` 字典类本身定义在哪个文件？
- Expected: src/flask/config.py
- Top-10: src/flask/config.py, src/flask/sansio/app.py, src/flask/app.py, src/flask/__init__.py, src/flask/cli.py, tests/test_config.py, src/flask/testing.py, src/flask/ctx.py, src/flask/sessions.py, src/flask/sansio/scaffold.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 742 ms

### Q61 (configuration_lookup, difficulty 3)
- Query: 讲解全部内置配置项含义的官方文档页面是哪个？
- Expected: docs/config.rst
- Top-10: docs/config.rst, docs/conf.py, docs/extensiondev.rst, .readthedocs.yaml, tests/static/config.json, docs/templating.rst, docs/cli.rst, docs/extensions.rst, docs/tutorial/templates.rst, .github/ISSUE_TEMPLATE/config.yml
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 431 ms

### Q62 (configuration_lookup, difficulty 3)
- Query: 教程示例里通过 `from_mapping` 在应用工厂中注入配置的地方在哪里？
- Expected: examples/tutorial/flaskr/__init__.py
- Top-10: src/flask/config.py, examples/tutorial/flaskr/__init__.py, src/flask/sansio/app.py, src/flask/app.py, src/flask/sansio/blueprints.py, src/flask/cli.py, examples/celery/make_celery.py, src/flask/__init__.py, src/flask/globals.py, src/flask/templating.py
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 394 ms

### Q63 (configuration_lookup, difficulty 2)
- Query: 测试用应用读取的 `.flaskenv` 环境配置文件在哪里？
- Expected: tests/test_apps/.flaskenv
- Top-10: src/flask/cli.py, src/flask/config.py, src/flask/testing.py, src/flask/helpers.py, src/flask/app.py, src/flask/sansio/app.py, src/flask/globals.py, src/flask/templating.py, examples/tutorial/README.rst, tests/test_apps/.flaskenv
- Top-1: 0 | nDCG@10: 0.289 | Points: 0.29 / 2
- Invalid numbered lines: 0
- Elapsed: 739 ms

### Q64 (component_location, difficulty 3)
- Query: 与 WSGI 无关的核心实现（sansio）由哪些文件组成？
- Expected: src/flask/sansio/app.py, src/flask/sansio/blueprints.py, src/flask/sansio/scaffold.py, src/flask/sansio/README.md
- Top-10: src/flask/sansio/README.md, src/flask/app.py, src/flask/sansio/app.py, src/flask/cli.py, src/flask/sansio/scaffold.py, src/flask/wrappers.py, src/flask/blueprints.py, src/flask/ctx.py, src/flask/testing.py, README.md
- Top-1: 1 | nDCG@10: 0.670 | Points: 1.67 / 2
- Invalid numbered lines: 0
- Elapsed: 782 ms

### Q65 (component_location, difficulty 2)
- Query: 基于 blinker 的信号（request_started 等）定义在哪个文件？
- Expected: src/flask/signals.py
- Top-10: src/flask/signals.py, src/flask/__init__.py, src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/ctx.py, src/flask/helpers.py, src/flask/blueprints.py, src/flask/wrappers.py, src/flask/sansio/app.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 789 ms

### Q66 (component_location, difficulty 2)
- Query: `request`/`g`/`current_app` 这些全局代理对象定义在哪里？
- Expected: src/flask/globals.py
- Top-10: examples/javascript/js_example/templates/xhr.html, src/flask/globals.py, src/flask/templating.py, src/flask/app.py, src/flask/ctx.py, src/flask/__init__.py, src/flask/sansio/app.py, src/flask/sansio/blueprints.py, src/flask/helpers.py, src/flask/sansio/scaffold.py
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 403 ms

### Q67 (component_location, difficulty 2)
- Query: 应用上下文与请求上下文对象（AppContext/RequestContext）在哪个文件？
- Expected: src/flask/ctx.py
- Top-10: src/flask/ctx.py, src/flask/app.py, src/flask/globals.py, src/flask/templating.py, src/flask/sansio/app.py, src/flask/sessions.py, src/flask/wrappers.py, src/flask/sansio/scaffold.py, src/flask/__init__.py, src/flask/cli.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 743 ms

### Q68 (component_location, difficulty 2)
- Query: 对 Werkzeug 的 Request/Response 做封装的子类定义在哪里？
- Expected: src/flask/wrappers.py
- Top-10: src/flask/wrappers.py, docs/patterns/subclassing.rst, src/flask/ctx.py, src/flask/views.py, src/flask/sansio/app.py, src/flask/helpers.py, src/flask/sessions.py, tests/test_reqctx.py, docs/reqcontext.rst, tests/test_request.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 808 ms

### Q69 (component_location, difficulty 1)
- Query: 基于类的视图（View / MethodView）实现在哪个文件？
- Expected: src/flask/views.py
- Top-10: src/flask/views.py, src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/sansio/app.py, src/flask/wrappers.py, src/flask/__init__.py, src/flask/blueprints.py, src/flask/typing.py, src/flask/ctx.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 764 ms

### Q70 (api_usage, difficulty 2)
- Query: `render_template` 渲染模板的实现在哪里？
- Expected: src/flask/templating.py
- Top-10: src/flask/templating.py, src/flask/__init__.py, src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/sansio/app.py, src/flask/helpers.py, src/flask/debughelpers.py, src/flask/signals.py, examples/tutorial/flaskr/templates/base.html
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 749 ms

### Q71 (api_usage, difficulty 2)
- Query: `url_for` 反向构建 URL 的函数定义在哪个文件？
- Expected: src/flask/helpers.py
- Top-10: src/flask/helpers.py, src/flask/app.py, src/flask/sansio/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/__init__.py, src/flask/wrappers.py, src/flask/testing.py, src/flask/views.py, src/flask/debughelpers.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 442 ms

### Q72 (api_usage, difficulty 3)
- Query: `make_response` 把多种返回值规整成 Response 的实现位于哪里？
- Expected: src/flask/app.py
- Top-10: src/flask/helpers.py, src/flask/app.py, src/flask/wrappers.py, src/flask/typing.py, src/flask/json/provider.py, src/flask/json/__init__.py, src/flask/ctx.py, src/flask/sansio/scaffold.py, src/flask/__init__.py, src/flask/sessions.py
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 733 ms

### Q73 (api_usage, difficulty 2)
- Query: `send_file` / `send_from_directory` 发送文件的辅助函数在哪里？
- Expected: src/flask/helpers.py
- Top-10: src/flask/helpers.py, src/flask/app.py, src/flask/__init__.py, src/flask/blueprints.py, src/flask/sansio/scaffold.py, src/flask/sansio/app.py, src/flask/debughelpers.py, src/flask/cli.py, src/flask/wrappers.py, src/flask/templating.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 716 ms

### Q74 (api_usage, difficulty 2)
- Query: `abort` 与 `redirect` 这两个控制流辅助函数定义在哪里？
- Expected: src/flask/helpers.py
- Top-10: src/flask/helpers.py, src/flask/sansio/app.py, tests/test_helpers.py, src/flask/__init__.py, src/flask/app.py, src/flask/debughelpers.py, src/flask/globals.py, src/flask/sansio/scaffold.py, src/flask/sansio/README.md, src/flask/views.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 395 ms

### Q75 (api_usage, difficulty 3)
- Query: `request`/`session` 等通过 LocalProxy 暴露的全局访问器定义在哪里？
- Expected: src/flask/globals.py
- Top-10: examples/javascript/js_example/templates/xhr.html, src/flask/ctx.py, src/flask/globals.py, src/flask/templating.py, src/flask/app.py, src/flask/__init__.py, src/flask/sessions.py, src/flask/sansio/app.py, src/flask/helpers.py, src/flask/wrappers.py
- Top-1: 0 | nDCG@10: 0.500 | Points: 0.50 / 2
- Invalid numbered lines: 0
- Elapsed: 394 ms

### Q76 (semantic_feature, difficulty 2)
- Query: Flask 用于跨组件解耦通知的信号机制由哪些信号构成、在哪里定义？
- Expected: src/flask/signals.py
- Top-10: src/flask/signals.py, src/flask/__init__.py, src/flask/app.py, src/flask/helpers.py, src/flask/sansio/app.py, src/flask/ctx.py, src/flask/sansio/blueprints.py, src/flask/sansio/scaffold.py, src/flask/templating.py, src/flask/blueprints.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 734 ms

### Q77 (semantic_feature, difficulty 3)
- Query: 为视图返回值与处理器提供类型别名的模块在哪里？
- Expected: src/flask/typing.py
- Top-10: tests/type_check/typing_route.py, src/flask/typing.py, src/flask/views.py, docs/views.rst, tests/type_check/typing_error_handler.py, tests/type_check/typing_app_decorators.py, docs/patterns/viewdecorators.rst, tests/test_views.py, docs/tutorial/views.rst, docs/patterns/urlprocessors.rst
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 759 ms

### Q78 (semantic_feature, difficulty 2)
- Query: flash 消息在模板中读取（`get_flashed_messages`）的逻辑在哪里？
- Expected: src/flask/helpers.py
- Top-10: src/flask/helpers.py, src/flask/__init__.py, src/flask/signals.py, src/flask/app.py, src/flask/templating.py, src/flask/ctx.py, src/flask/globals.py, examples/tutorial/flaskr/templates/base.html, src/flask/sessions.py, src/flask/wrappers.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 404 ms

### Q79 (semantic_feature, difficulty 3)
- Query: 调试模式下增强错误提示（如表单 enctype 错误、调试 KeyError）的辅助逻辑在哪里？
- Expected: src/flask/debughelpers.py
- Top-10: src/flask/debughelpers.py, src/flask/wrappers.py, src/flask/app.py, src/flask/sansio/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/cli.py, src/flask/helpers.py, src/flask/logging.py, src/flask/sessions.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 725 ms

### Q80 (error_handling, difficulty 3)
- Query: 未捕获异常发生时触发 `got_request_exception` 信号的位置在哪里？
- Expected: src/flask/app.py, src/flask/signals.py
- Top-10: src/flask/app.py, src/flask/sansio/app.py, src/flask/sansio/scaffold.py, src/flask/wrappers.py, src/flask/debughelpers.py, src/flask/sansio/blueprints.py, src/flask/signals.py, src/flask/helpers.py, src/flask/ctx.py, src/flask/__init__.py
- Top-1: 1 | nDCG@10: 0.887 | Points: 1.89 / 2
- Invalid numbered lines: 0
- Elapsed: 746 ms

### Q81 (error_handling, difficulty 3)
- Query: 声明哪些 HTTPException 应被自动捕获而非冒泡的配置项（`trap_http_exception`）在哪里？
- Expected: src/flask/sansio/app.py
- Top-10: src/flask/sansio/app.py, src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/wrappers.py, src/flask/sansio/blueprints.py, src/flask/debughelpers.py, src/flask/helpers.py, src/flask/ctx.py, src/flask/typing.py, src/flask/cli.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 111 ms

### Q82 (error_handling, difficulty 2)
- Query: `abort()` 抛出 HTTPException 从而触发错误处理的源头在哪里？
- Expected: src/flask/helpers.py
- Top-10: src/flask/helpers.py, src/flask/sansio/app.py, src/flask/app.py, src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/ctx.py, src/flask/wrappers.py, src/flask/debughelpers.py, src/flask/cli.py, src/flask/typing.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 111 ms

### Q83 (error_handling, difficulty 2)
- Query: `@errorhandler` 装饰器注册自定义错误处理器的底层实现在哪里？
- Expected: src/flask/sansio/scaffold.py
- Top-10: src/flask/sansio/scaffold.py, src/flask/sansio/blueprints.py, src/flask/sansio/app.py, src/flask/app.py, src/flask/typing.py, src/flask/debughelpers.py, src/flask/cli.py, src/flask/ctx.py, src/flask/helpers.py, src/flask/globals.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 108 ms

### Q84 (error_handling, difficulty 3)
- Query: 完整请求分发流程中用 try/except 包裹并转入错误处理的方法在哪里？
- Expected: src/flask/app.py
- Top-10: tests/test_user_error_handler.py, src/flask/sansio/app.py, docs/errorhandling.rst, docs/reqcontext.rst, tests/test_reqctx.py, tests/type_check/typing_error_handler.py, src/flask/app.py, src/flask/wrappers.py, src/flask/sansio/blueprints.py, src/flask/ctx.py
- Top-1: 0 | nDCG@10: 0.333 | Points: 0.33 / 2
- Invalid numbered lines: 0
- Elapsed: 156 ms

### Q85 (error_handling, difficulty 2)
- Query: 专门验证用户自定义错误处理器行为的测试文件是哪个？
- Expected: tests/test_user_error_handler.py
- Top-10: tests/test_user_error_handler.py, tests/test_basic.py, tests/type_check/typing_error_handler.py, docs/errorhandling.rst, tests/test_appctx.py, tests/test_helpers.py, examples/javascript/tests/conftest.py, tests/test_config.py, examples/tutorial/tests/test_auth.py, tests/test_views.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 161 ms

### Q86 (error_handling, difficulty 3)
- Query: 调试模式下针对调试文件 KeyError 的友好错误类定义在哪里？
- Expected: src/flask/debughelpers.py
- Top-10: src/flask/debughelpers.py, src/flask/app.py, src/flask/sansio/app.py, src/flask/wrappers.py, src/flask/sansio/scaffold.py, src/flask/cli.py, src/flask/sessions.py, src/flask/sansio/blueprints.py, src/flask/helpers.py, src/flask/config.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 115 ms

### Q87 (architecture_understanding, difficulty 3)
- Query: Flask 对外公共 API 的聚合导出入口（用 `as` 再导出、无 `__all__`）是哪个文件？
- Expected: src/flask/__init__.py
- Top-10: src/flask/sessions.py, src/flask/__init__.py, src/flask/app.py, src/flask/blueprints.py, src/flask/sansio/app.py, src/flask/__main__.py, src/flask/sansio/scaffold.py, src/flask/helpers.py, src/flask/cli.py, examples/tutorial/flaskr/__init__.py
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 113 ms

### Q88 (architecture_understanding, difficulty 3)
- Query: 应用/请求上下文的入栈出栈（push/pop）生命周期在哪里实现？
- Expected: src/flask/ctx.py
- Top-10: src/flask/ctx.py, src/flask/sansio/app.py, src/flask/app.py, src/flask/testing.py, src/flask/sansio/scaffold.py, src/flask/globals.py, src/flask/cli.py, src/flask/templating.py, src/flask/sansio/blueprints.py, src/flask/helpers.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 124 ms

### Q89 (architecture_understanding, difficulty 3)
- Query: 用 ContextVar + LocalProxy 让全局对象在多线程/异步下隔离的机制在哪里？
- Expected: src/flask/globals.py
- Top-10: src/flask/globals.py, src/flask/ctx.py, src/flask/templating.py, src/flask/app.py, src/flask/helpers.py, src/flask/sansio/README.md, src/flask/sansio/app.py, src/flask/sansio/scaffold.py, src/flask/__init__.py, src/flask/testing.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 112 ms

### Q90 (architecture_understanding, difficulty 2)
- Query: Flask 对 Werkzeug Request/Response 的扩展封装层次在哪个文件？
- Expected: src/flask/wrappers.py
- Top-10: src/flask/wrappers.py, src/flask/app.py, src/flask/helpers.py, src/flask/sansio/app.py, src/flask/ctx.py, src/flask/globals.py, src/flask/sessions.py, src/flask/views.py, src/flask/sansio/blueprints.py, src/flask/cli.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 155 ms

### Q91 (architecture_understanding, difficulty 3)
- Query: 解释 sansio（无 I/O 核心）设计动机与边界的说明文档在哪里？
- Expected: src/flask/sansio/README.md
- Top-10: src/flask/sansio/README.md, src/flask/sansio/scaffold.py, docs/design.rst, src/flask/sansio/app.py, src/flask/sansio/blueprints.py, docs/deploying/eventlet.rst, docs/patterns/singlepageapplications.rst, docs/signals.rst, docs/api.rst, docs/deploying/waitress.rst
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 156 ms

### Q92 (architecture_understanding, difficulty 3)
- Query: 作为 WSGI 应用真正入口的 `wsgi_app` / `__call__` 在哪里？
- Expected: src/flask/app.py
- Top-10: examples/celery/src/task_app/__init__.py, src/flask/app.py, src/flask/cli.py, src/flask/sansio/app.py, src/flask/ctx.py, tests/test_basic.py, src/flask/logging.py, src/flask/globals.py, src/flask/wrappers.py, src/flask/sansio/scaffold.py
- Top-1: 0 | nDCG@10: 0.631 | Points: 0.63 / 2
- Invalid numbered lines: 0
- Elapsed: 111 ms

### Q93 (architecture_understanding, difficulty 3)
- Query: Blueprint 的具体实现与其 sansio 基类分别在哪里？
- Expected: src/flask/blueprints.py, src/flask/sansio/blueprints.py
- Top-10: src/flask/blueprints.py, src/flask/sansio/blueprints.py, src/flask/sansio/app.py, src/flask/wrappers.py, src/flask/sansio/scaffold.py, src/flask/templating.py, src/flask/sansio/README.md, examples/tutorial/flaskr/__init__.py, src/flask/app.py, src/flask/views.py
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 112 ms

### Q94 (cross_language, difficulty 2)
- Query: 教程登录视图与其对应的登录/注册模板分别在哪里？
- Expected: examples/tutorial/flaskr/auth.py, examples/tutorial/flaskr/templates/auth/login.html, examples/tutorial/flaskr/templates/auth/register.html
- Top-10: examples/tutorial/flaskr/templates/auth/login.html, docs/tutorial/templates.rst, docs/tutorial/views.rst, examples/tutorial/flaskr/templates/auth/register.html, examples/tutorial/flaskr/templates/base.html, examples/tutorial/flaskr/auth.py, tests/test_apps/blueprintapp/apps/admin/templates/admin/index.html, docs/views.rst, examples/tutorial/flaskr/templates/blog/index.html, examples/javascript/js_example/views.py
- Top-1: 1 | nDCG@10: 0.684 | Points: 1.68 / 2
- Invalid numbered lines: 0
- Elapsed: 151 ms

### Q95 (cross_language, difficulty 2)
- Query: 教程博客视图与其文章列表/新建/编辑模板的对应关系在哪里？
- Expected: examples/tutorial/flaskr/blog.py, examples/tutorial/flaskr/templates/blog/index.html, examples/tutorial/flaskr/templates/blog/create.html
- Top-10: docs/tutorial/blog.rst, examples/tutorial/flaskr/templates/blog/index.html, examples/tutorial/flaskr/blog.py, examples/tutorial/flaskr/templates/blog/create.html, examples/tutorial/flaskr/templates/blog/update.html, docs/tutorial/views.rst, docs/tutorial/templates.rst, examples/tutorial/tests/test_blog.py, docs/views.rst, tests/test_apps/blueprintapp/apps/admin/templates/admin/index.html
- Top-1: 0 | nDCG@10: 0.658 | Points: 0.66 / 2
- Invalid numbered lines: 0
- Elapsed: 167 ms

### Q96 (cross_language, difficulty 3)
- Query: 教程数据库初始化代码与其 SQL 建表脚本分别在哪里？
- Expected: examples/tutorial/flaskr/db.py, examples/tutorial/flaskr/schema.sql
- Top-10: examples/tutorial/flaskr/schema.sql, examples/tutorial/flaskr/db.py, examples/tutorial/README.rst, examples/tutorial/flaskr/__init__.py, examples/tutorial/flaskr/blog.py, examples/tutorial/pyproject.toml, examples/tutorial/.gitignore, src/flask/sansio/app.py, examples/tutorial/flaskr/auth.py, src/flask/cli.py
- Top-1: 1 | nDCG@10: 0.860 | Points: 1.86 / 2
- Invalid numbered lines: 0
- Elapsed: 392 ms

### Q97 (cross_language, difficulty 2)
- Query: 教程应用所有页面继承的基础布局模板在哪里？
- Expected: examples/tutorial/flaskr/templates/base.html
- Top-10: docs/tutorial/templates.rst, docs/patterns/templateinheritance.rst, examples/tutorial/flaskr/templates/base.html, docs/tutorial/layout.rst, tests/test_apps/blueprintapp/apps/admin/templates/admin/index.html, tests/test_apps/blueprintapp/apps/frontend/templates/frontend/index.html, examples/tutorial/flaskr/static/style.css, tests/templates/context_template.html, tests/templates/simple_template.html, examples/tutorial/flaskr/templates/auth/register.html
- Top-1: 0 | nDCG@10: 0.500 | Points: 0.50 / 2
- Invalid numbered lines: 0
- Elapsed: 769 ms

### Q98 (cross_language, difficulty 3)
- Query: Celery 示例的视图处理与其前端页面模板分别在哪里？
- Expected: examples/celery/src/task_app/views.py, examples/celery/src/task_app/templates/index.html
- Top-10: examples/celery/src/task_app/views.py, examples/celery/src/task_app/templates/index.html, examples/celery/README.md, examples/celery/src/task_app/__init__.py, docs/patterns/celery.rst, examples/celery/make_celery.py, examples/celery/pyproject.toml, examples/celery/src/task_app/tasks.py, examples/javascript/js_example/views.py, examples/celery/requirements.txt
- Top-1: 1 | nDCG@10: 1.000 | Points: 2.00 / 2
- Invalid numbered lines: 0
- Elapsed: 796 ms

### Q99 (cross_language, difficulty 3)
- Query: 把 Flask 与 Celery 集成的工厂函数与实际任务定义分别在哪里？
- Expected: examples/celery/make_celery.py, examples/celery/src/task_app/tasks.py
- Top-10: docs/patterns/celery.rst, examples/celery/make_celery.py, examples/celery/src/task_app/__init__.py, examples/celery/src/task_app/views.py, examples/celery/README.md, examples/celery/pyproject.toml, examples/celery/src/task_app/tasks.py, examples/celery/src/task_app/templates/index.html, examples/celery/requirements.txt, tests/test_apps/cliapp/factory.py
- Top-1: 0 | nDCG@10: 0.606 | Points: 0.61 / 2
- Invalid numbered lines: 0
- Elapsed: 815 ms

### Q100 (cross_language, difficulty 3)
- Query: JavaScript 示例里前端 fetch/XHR/jQuery 三种调用与后端处理视图分别在哪里？
- Expected: examples/javascript/js_example/views.py, examples/javascript/js_example/templates/base.html
- Top-10: examples/javascript/README.rst, examples/javascript/js_example/views.py, examples/javascript/js_example/templates/xhr.html, examples/javascript/js_example/templates/base.html, examples/javascript/js_example/templates/fetch.html, examples/javascript/js_example/templates/jquery.html, examples/javascript/js_example/__init__.py, examples/javascript/pyproject.toml, src/flask/app.py, src/flask/views.py
- Top-1: 0 | nDCG@10: 0.643 | Points: 0.64 / 2
- Invalid numbered lines: 0
- Elapsed: 399 ms
