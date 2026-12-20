// Populate the sidebar
//
// This is a script, and not included directly in the page, to control the total size of the book.
// The TOC contains an entry for each page, so if each page includes a copy of the TOC,
// the total size of the page becomes O(n**2).
class MDBookSidebarScrollbox extends HTMLElement {
    constructor() {
        super();
    }
    connectedCallback() {
        this.innerHTML = '<ol class="chapter"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="说明.html"><strong aria-hidden="true">1.</strong> 说明</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="安装.html"><strong aria-hidden="true">1.1.</strong> 安装</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="预备知识.html"><strong aria-hidden="true">1.1.1.</strong> 预备知识</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="安装包.html"><strong aria-hidden="true">1.1.2.</strong> 安装包</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="预制二进制文件.html"><strong aria-hidden="true">1.1.3.</strong> 预制二进制文件</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="github-actions.html"><strong aria-hidden="true">1.1.4.</strong> GitHub Actions</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="发布-rss-订阅.html"><strong aria-hidden="true">1.1.5.</strong> 发布 RSS 订阅</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="nodejs-安装.html"><strong aria-hidden="true">1.1.6.</strong> Node.js 安装</a></span></li></ol><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="向后兼容性.html"><strong aria-hidden="true">1.2.</strong> 向后兼容性</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="编辑器支持.html"><strong aria-hidden="true">1.3.</strong> 编辑器支持</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="vim-和-neovim.html"><strong aria-hidden="true">1.3.1.</strong> Vim 和 Neovim</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="emacs.html"><strong aria-hidden="true">1.3.2.</strong> Emacs</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="visual-studio-code.html"><strong aria-hidden="true">1.3.3.</strong> Visual Studio Code</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="jetbrains-ides.html"><strong aria-hidden="true">1.3.4.</strong> JetBrains IDEs</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="kakoune.html"><strong aria-hidden="true">1.3.5.</strong> Kakoune</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="sublime-text.html"><strong aria-hidden="true">1.3.6.</strong> Sublime Text</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="其它编辑器.html"><strong aria-hidden="true">1.3.7.</strong> 其它编辑器</a></span></li></ol><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="快速开始.html"><strong aria-hidden="true">1.4.</strong> 快速开始</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="示例.html"><strong aria-hidden="true">1.5.</strong> 示例</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="特性介绍.html"><strong aria-hidden="true">1.6.</strong> 特性介绍</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="默认配方.html"><strong aria-hidden="true">1.6.1.</strong> 默认配方</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="列出可用的配方.html"><strong aria-hidden="true">1.6.2.</strong> 列出可用的配方</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="别名.html"><strong aria-hidden="true">1.6.3.</strong> 别名</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="设置.html"><strong aria-hidden="true">1.6.4.</strong> 设置</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="文档注释.html"><strong aria-hidden="true">1.6.5.</strong> 文档注释</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="变量和替换.html"><strong aria-hidden="true">1.6.6.</strong> 变量和替换</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="字符串.html"><strong aria-hidden="true">1.6.7.</strong> 字符串</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="错误忽略.html"><strong aria-hidden="true">1.6.8.</strong> 错误忽略</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="函数.html"><strong aria-hidden="true">1.6.9.</strong> 函数</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="配方属性.html"><strong aria-hidden="true">1.6.10.</strong> 配方属性</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="使用反引号的命令求值.html"><strong aria-hidden="true">1.6.11.</strong> 使用反引号的命令求值</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="条件表达式.html"><strong aria-hidden="true">1.6.12.</strong> 条件表达式</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="出现错误停止执行.html"><strong aria-hidden="true">1.6.13.</strong> 出现错误停止执行</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="从命令行设置变量.html"><strong aria-hidden="true">1.6.14.</strong> 从命令行设置变量</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="获取和设置环境变量.html"><strong aria-hidden="true">1.6.15.</strong> 获取和设置环境变量</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="配方参数.html"><strong aria-hidden="true">1.6.16.</strong> 配方参数</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="在配方的末尾运行配方.html"><strong aria-hidden="true">1.6.17.</strong> 在配方的末尾运行配方</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="在配方中间运行配方.html"><strong aria-hidden="true">1.6.18.</strong> 在配方中间运行配方</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="用其他语言书写配方.html"><strong aria-hidden="true">1.6.19.</strong> 用其他语言书写配方</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="更加安全的-bash-shebang-配方.html"><strong aria-hidden="true">1.6.20.</strong> 更加安全的 Bash Shebang 配方</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="在配方中设置变量.html"><strong aria-hidden="true">1.6.21.</strong> 在配方中设置变量</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="在配方之间共享环境变量.html"><strong aria-hidden="true">1.6.22.</strong> 在配方之间共享环境变量</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="改变配方中的工作目录.html"><strong aria-hidden="true">1.6.23.</strong> 改变配方中的工作目录</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="缩进.html"><strong aria-hidden="true">1.6.24.</strong> 缩进</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="多行结构.html"><strong aria-hidden="true">1.6.25.</strong> 多行结构</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="命令行选项.html"><strong aria-hidden="true">1.6.26.</strong> 命令行选项</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="私有配方.html"><strong aria-hidden="true">1.6.27.</strong> 私有配方</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="安静配方.html"><strong aria-hidden="true">1.6.28.</strong> 安静配方</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="通过交互式选择器选择要运行的配方.html"><strong aria-hidden="true">1.6.29.</strong> 通过交互式选择器选择要运行的配方</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="在其他目录下调用-justfile.html"><strong aria-hidden="true">1.6.30.</strong> 在其他目录下调用 justfile</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="隐藏-justfile.html"><strong aria-hidden="true">1.6.31.</strong> 隐藏 justfile</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="just-脚本.html"><strong aria-hidden="true">1.6.32.</strong> Just 脚本</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="将-justfile-转为json文件.html"><strong aria-hidden="true">1.6.33.</strong> 将 justfile 转为JSON文件</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="回退到父-justfile.html"><strong aria-hidden="true">1.6.34.</strong> 回退到父 justfile</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="避免参数分割.html"><strong aria-hidden="true">1.6.35.</strong> 避免参数分割</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="配置-shell.html"><strong aria-hidden="true">1.6.36.</strong> 配置 Shell</a></span></li></ol><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="更新日志.html"><strong aria-hidden="true">1.7.</strong> 更新日志</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="杂项.html"><strong aria-hidden="true">1.8.</strong> 杂项</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="配套工具.html"><strong aria-hidden="true">1.8.1.</strong> 配套工具</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="并行运行任务.html"><strong aria-hidden="true">1.8.2.</strong> 并行运行任务</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="shell-别名.html"><strong aria-hidden="true">1.8.3.</strong> Shell 别名</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="shell-自动补全脚本.html"><strong aria-hidden="true">1.8.4.</strong> Shell 自动补全脚本</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="语法.html"><strong aria-hidden="true">1.8.5.</strong> 语法</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="justsh.html"><strong aria-hidden="true">1.8.6.</strong> just.sh</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="用户-justfile.html"><strong aria-hidden="true">1.8.7.</strong> 用户 justfile</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="nodejs-packagejson-脚本兼容性.html"><strong aria-hidden="true">1.8.8.</strong> Node.js package.json 脚本兼容性</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="替代方案.html"><strong aria-hidden="true">1.8.9.</strong> 替代方案</a></span></li></ol><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="贡献.html"><strong aria-hidden="true">1.9.</strong> 贡献</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="janus.html"><strong aria-hidden="true">1.9.1.</strong> Janus</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="最小支持的-rust-版本.html"><strong aria-hidden="true">1.9.2.</strong> 最小支持的 Rust 版本</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="新版本.html"><strong aria-hidden="true">1.9.3.</strong> 新版本</a></span></li></ol><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="常见问题.html"><strong aria-hidden="true">1.10.</strong> 常见问题</a></span><ol class="section"><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="just-避免了-make-的哪些特异性.html"><strong aria-hidden="true">1.10.1.</strong> Just 避免了 Make 的哪些特异性？</a></span></li><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="just-和-cargo-构建脚本之间有什么关系.html"><strong aria-hidden="true">1.10.2.</strong> Just 和 Cargo 构建脚本之间有什么关系？</a></span></li></ol><li class="chapter-item expanded "><span class="chapter-link-wrapper"><a href="进一步漫谈.html"><strong aria-hidden="true">1.11.</strong> 进一步漫谈</a></span></li></ol></li></ol>';
        // Set the current, active page, and reveal it if it's hidden
        let current_page = document.location.href.toString().split('#')[0].split('?')[0];
        if (current_page.endsWith('/')) {
            current_page += 'index.html';
        }
        const links = Array.prototype.slice.call(this.querySelectorAll('a'));
        const l = links.length;
        for (let i = 0; i < l; ++i) {
            const link = links[i];
            const href = link.getAttribute('href');
            if (href && !href.startsWith('#') && !/^(?:[a-z+]+:)?\/\//.test(href)) {
                link.href = path_to_root + href;
            }
            // The 'index' page is supposed to alias the first chapter in the book.
            // Check both with and without the '.html' suffix to be robust against pretty URLs
            if (link.href.replace(/\.html$/, '') === current_page.replace(/\.html$/, '')
                || i === 0
                && path_to_root === ''
                && current_page.endsWith('/index.html')) {
                link.classList.add('active');
                let parent = link.parentElement;
                while (parent) {
                    if (parent.tagName === 'LI' && parent.classList.contains('chapter-item')) {
                        parent.classList.add('expanded');
                    }
                    parent = parent.parentElement;
                }
            }
        }
        // Track and set sidebar scroll position
        this.addEventListener('click', e => {
            if (e.target.tagName === 'A') {
                const clientRect = e.target.getBoundingClientRect();
                const sidebarRect = this.getBoundingClientRect();
                sessionStorage.setItem('sidebar-scroll-offset', clientRect.top - sidebarRect.top);
            }
        }, { passive: true });
        const sidebarScrollOffset = sessionStorage.getItem('sidebar-scroll-offset');
        sessionStorage.removeItem('sidebar-scroll-offset');
        if (sidebarScrollOffset !== null) {
            // preserve sidebar scroll position when navigating via links within sidebar
            const activeSection = this.querySelector('.active');
            if (activeSection) {
                const clientRect = activeSection.getBoundingClientRect();
                const sidebarRect = this.getBoundingClientRect();
                const currentOffset = clientRect.top - sidebarRect.top;
                this.scrollTop += currentOffset - parseFloat(sidebarScrollOffset);
            }
        } else {
            // scroll sidebar to current active section when navigating via
            // 'next/previous chapter' buttons
            const activeSection = document.querySelector('#mdbook-sidebar .active');
            if (activeSection) {
                activeSection.scrollIntoView({ block: 'center' });
            }
        }
        // Toggle buttons
        const sidebarAnchorToggles = document.querySelectorAll('.chapter-fold-toggle');
        function toggleSection(ev) {
            ev.currentTarget.parentElement.parentElement.classList.toggle('expanded');
        }
        Array.from(sidebarAnchorToggles).forEach(el => {
            el.addEventListener('click', toggleSection);
        });
    }
}
window.customElements.define('mdbook-sidebar-scrollbox', MDBookSidebarScrollbox);


// ---------------------------------------------------------------------------
// Support for dynamically adding headers to the sidebar.

(function() {
    // This is used to detect which direction the page has scrolled since the
    // last scroll event.
    let lastKnownScrollPosition = 0;
    // This is the threshold in px from the top of the screen where it will
    // consider a header the "current" header when scrolling down.
    const defaultDownThreshold = 150;
    // Same as defaultDownThreshold, except when scrolling up.
    const defaultUpThreshold = 300;
    // The threshold is a virtual horizontal line on the screen where it
    // considers the "current" header to be above the line. The threshold is
    // modified dynamically to handle headers that are near the bottom of the
    // screen, and to slightly offset the behavior when scrolling up vs down.
    let threshold = defaultDownThreshold;
    // This is used to disable updates while scrolling. This is needed when
    // clicking the header in the sidebar, which triggers a scroll event. It
    // is somewhat finicky to detect when the scroll has finished, so this
    // uses a relatively dumb system of disabling scroll updates for a short
    // time after the click.
    let disableScroll = false;
    // Array of header elements on the page.
    let headers;
    // Array of li elements that are initially collapsed headers in the sidebar.
    // I'm not sure why eslint seems to have a false positive here.
    // eslint-disable-next-line prefer-const
    let headerToggles = [];
    // This is a debugging tool for the threshold which you can enable in the console.
    let thresholdDebug = false;

    // Updates the threshold based on the scroll position.
    function updateThreshold() {
        const scrollTop = window.pageYOffset || document.documentElement.scrollTop;
        const windowHeight = window.innerHeight;
        const documentHeight = document.documentElement.scrollHeight;

        // The number of pixels below the viewport, at most documentHeight.
        // This is used to push the threshold down to the bottom of the page
        // as the user scrolls towards the bottom.
        const pixelsBelow = Math.max(0, documentHeight - (scrollTop + windowHeight));
        // The number of pixels above the viewport, at least defaultDownThreshold.
        // Similar to pixelsBelow, this is used to push the threshold back towards
        // the top when reaching the top of the page.
        const pixelsAbove = Math.max(0, defaultDownThreshold - scrollTop);
        // How much the threshold should be offset once it gets close to the
        // bottom of the page.
        const bottomAdd = Math.max(0, windowHeight - pixelsBelow - defaultDownThreshold);
        let adjustedBottomAdd = bottomAdd;

        // Adjusts bottomAdd for a small document. The calculation above
        // assumes the document is at least twice the windowheight in size. If
        // it is less than that, then bottomAdd needs to be shrunk
        // proportional to the difference in size.
        if (documentHeight < windowHeight * 2) {
            const maxPixelsBelow = documentHeight - windowHeight;
            const t = 1 - pixelsBelow / Math.max(1, maxPixelsBelow);
            const clamp = Math.max(0, Math.min(1, t));
            adjustedBottomAdd *= clamp;
        }

        let scrollingDown = true;
        if (scrollTop < lastKnownScrollPosition) {
            scrollingDown = false;
        }

        if (scrollingDown) {
            // When scrolling down, move the threshold up towards the default
            // downwards threshold position. If near the bottom of the page,
            // adjustedBottomAdd will offset the threshold towards the bottom
            // of the page.
            const amountScrolledDown = scrollTop - lastKnownScrollPosition;
            const adjustedDefault = defaultDownThreshold + adjustedBottomAdd;
            threshold = Math.max(adjustedDefault, threshold - amountScrolledDown);
        } else {
            // When scrolling up, move the threshold down towards the default
            // upwards threshold position. If near the bottom of the page,
            // quickly transition the threshold back up where it normally
            // belongs.
            const amountScrolledUp = lastKnownScrollPosition - scrollTop;
            const adjustedDefault = defaultUpThreshold - pixelsAbove
                + Math.max(0, adjustedBottomAdd - defaultDownThreshold);
            threshold = Math.min(adjustedDefault, threshold + amountScrolledUp);
        }

        if (documentHeight <= windowHeight) {
            threshold = 0;
        }

        if (thresholdDebug) {
            const id = 'mdbook-threshold-debug-data';
            let data = document.getElementById(id);
            if (data === null) {
                data = document.createElement('div');
                data.id = id;
                data.style.cssText = `
                    position: fixed;
                    top: 50px;
                    right: 10px;
                    background-color: 0xeeeeee;
                    z-index: 9999;
                    pointer-events: none;
                `;
                document.body.appendChild(data);
            }
            data.innerHTML = `
                <table>
                  <tr><td>documentHeight</td><td>${documentHeight.toFixed(1)}</td></tr>
                  <tr><td>windowHeight</td><td>${windowHeight.toFixed(1)}</td></tr>
                  <tr><td>scrollTop</td><td>${scrollTop.toFixed(1)}</td></tr>
                  <tr><td>pixelsAbove</td><td>${pixelsAbove.toFixed(1)}</td></tr>
                  <tr><td>pixelsBelow</td><td>${pixelsBelow.toFixed(1)}</td></tr>
                  <tr><td>bottomAdd</td><td>${bottomAdd.toFixed(1)}</td></tr>
                  <tr><td>adjustedBottomAdd</td><td>${adjustedBottomAdd.toFixed(1)}</td></tr>
                  <tr><td>scrollingDown</td><td>${scrollingDown}</td></tr>
                  <tr><td>threshold</td><td>${threshold.toFixed(1)}</td></tr>
                </table>
            `;
            drawDebugLine();
        }

        lastKnownScrollPosition = scrollTop;
    }

    function drawDebugLine() {
        if (!document.body) {
            return;
        }
        const id = 'mdbook-threshold-debug-line';
        const existingLine = document.getElementById(id);
        if (existingLine) {
            existingLine.remove();
        }
        const line = document.createElement('div');
        line.id = id;
        line.style.cssText = `
            position: fixed;
            top: ${threshold}px;
            left: 0;
            width: 100vw;
            height: 2px;
            background-color: red;
            z-index: 9999;
            pointer-events: none;
        `;
        document.body.appendChild(line);
    }

    function mdbookEnableThresholdDebug() {
        thresholdDebug = true;
        updateThreshold();
        drawDebugLine();
    }

    window.mdbookEnableThresholdDebug = mdbookEnableThresholdDebug;

    // Updates which headers in the sidebar should be expanded. If the current
    // header is inside a collapsed group, then it, and all its parents should
    // be expanded.
    function updateHeaderExpanded(currentA) {
        // Add expanded to all header-item li ancestors.
        let current = currentA.parentElement;
        while (current) {
            if (current.tagName === 'LI' && current.classList.contains('header-item')) {
                current.classList.add('expanded');
            }
            current = current.parentElement;
        }
    }

    // Updates which header is marked as the "current" header in the sidebar.
    // This is done with a virtual Y threshold, where headers at or below
    // that line will be considered the current one.
    function updateCurrentHeader() {
        if (!headers || !headers.length) {
            return;
        }

        // Reset the classes, which will be rebuilt below.
        const els = document.getElementsByClassName('current-header');
        for (const el of els) {
            el.classList.remove('current-header');
        }
        for (const toggle of headerToggles) {
            toggle.classList.remove('expanded');
        }

        // Find the last header that is above the threshold.
        let lastHeader = null;
        for (const header of headers) {
            const rect = header.getBoundingClientRect();
            if (rect.top <= threshold) {
                lastHeader = header;
            } else {
                break;
            }
        }
        if (lastHeader === null) {
            lastHeader = headers[0];
            const rect = lastHeader.getBoundingClientRect();
            const windowHeight = window.innerHeight;
            if (rect.top >= windowHeight) {
                return;
            }
        }

        // Get the anchor in the summary.
        const href = '#' + lastHeader.id;
        const a = [...document.querySelectorAll('.header-in-summary')]
            .find(element => element.getAttribute('href') === href);
        if (!a) {
            return;
        }

        a.classList.add('current-header');

        updateHeaderExpanded(a);
    }

    // Updates which header is "current" based on the threshold line.
    function reloadCurrentHeader() {
        if (disableScroll) {
            return;
        }
        updateThreshold();
        updateCurrentHeader();
    }


    // When clicking on a header in the sidebar, this adjusts the threshold so
    // that it is located next to the header. This is so that header becomes
    // "current".
    function headerThresholdClick(event) {
        // See disableScroll description why this is done.
        disableScroll = true;
        setTimeout(() => {
            disableScroll = false;
        }, 100);
        // requestAnimationFrame is used to delay the update of the "current"
        // header until after the scroll is done, and the header is in the new
        // position.
        requestAnimationFrame(() => {
            requestAnimationFrame(() => {
                // Closest is needed because if it has child elements like <code>.
                const a = event.target.closest('a');
                const href = a.getAttribute('href');
                const targetId = href.substring(1);
                const targetElement = document.getElementById(targetId);
                if (targetElement) {
                    threshold = targetElement.getBoundingClientRect().bottom;
                    updateCurrentHeader();
                }
            });
        });
    }

    // Takes the nodes from the given head and copies them over to the
    // destination, along with some filtering.
    function filterHeader(source, dest) {
        const clone = source.cloneNode(true);
        clone.querySelectorAll('mark').forEach(mark => {
            mark.replaceWith(...mark.childNodes);
        });
        dest.append(...clone.childNodes);
    }

    // Scans page for headers and adds them to the sidebar.
    document.addEventListener('DOMContentLoaded', function() {
        const activeSection = document.querySelector('#mdbook-sidebar .active');
        if (activeSection === null) {
            return;
        }

        const main = document.getElementsByTagName('main')[0];
        headers = Array.from(main.querySelectorAll('h2, h3, h4, h5, h6'))
            .filter(h => h.id !== '' && h.children.length && h.children[0].tagName === 'A');

        if (headers.length === 0) {
            return;
        }

        // Build a tree of headers in the sidebar.

        const stack = [];

        const firstLevel = parseInt(headers[0].tagName.charAt(1));
        for (let i = 1; i < firstLevel; i++) {
            const ol = document.createElement('ol');
            ol.classList.add('section');
            if (stack.length > 0) {
                stack[stack.length - 1].ol.appendChild(ol);
            }
            stack.push({level: i + 1, ol: ol});
        }

        // The level where it will start folding deeply nested headers.
        const foldLevel = 3;

        for (let i = 0; i < headers.length; i++) {
            const header = headers[i];
            const level = parseInt(header.tagName.charAt(1));

            const currentLevel = stack[stack.length - 1].level;
            if (level > currentLevel) {
                // Begin nesting to this level.
                for (let nextLevel = currentLevel + 1; nextLevel <= level; nextLevel++) {
                    const ol = document.createElement('ol');
                    ol.classList.add('section');
                    const last = stack[stack.length - 1];
                    const lastChild = last.ol.lastChild;
                    // Handle the case where jumping more than one nesting
                    // level, which doesn't have a list item to place this new
                    // list inside of.
                    if (lastChild) {
                        lastChild.appendChild(ol);
                    } else {
                        last.ol.appendChild(ol);
                    }
                    stack.push({level: nextLevel, ol: ol});
                }
            } else if (level < currentLevel) {
                while (stack.length > 1 && stack[stack.length - 1].level > level) {
                    stack.pop();
                }
            }

            const li = document.createElement('li');
            li.classList.add('header-item');
            li.classList.add('expanded');
            if (level < foldLevel) {
                li.classList.add('expanded');
            }
            const span = document.createElement('span');
            span.classList.add('chapter-link-wrapper');
            const a = document.createElement('a');
            span.appendChild(a);
            a.href = '#' + header.id;
            a.classList.add('header-in-summary');
            filterHeader(header.children[0], a);
            a.addEventListener('click', headerThresholdClick);
            const nextHeader = headers[i + 1];
            if (nextHeader !== undefined) {
                const nextLevel = parseInt(nextHeader.tagName.charAt(1));
                if (nextLevel > level && level >= foldLevel) {
                    const toggle = document.createElement('a');
                    toggle.classList.add('chapter-fold-toggle');
                    toggle.classList.add('header-toggle');
                    toggle.addEventListener('click', () => {
                        li.classList.toggle('expanded');
                    });
                    const toggleDiv = document.createElement('div');
                    toggleDiv.textContent = '❱';
                    toggle.appendChild(toggleDiv);
                    span.appendChild(toggle);
                    headerToggles.push(li);
                }
            }
            li.appendChild(span);

            const currentParent = stack[stack.length - 1];
            currentParent.ol.appendChild(li);
        }

        const onThisPage = document.createElement('div');
        onThisPage.classList.add('on-this-page');
        onThisPage.append(stack[0].ol);
        const activeItemSpan = activeSection.parentElement;
        activeItemSpan.after(onThisPage);
    });

    document.addEventListener('DOMContentLoaded', reloadCurrentHeader);
    document.addEventListener('scroll', reloadCurrentHeader, { passive: true });
})();

