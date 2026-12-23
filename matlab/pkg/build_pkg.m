function tarball = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Build the Octave package tarball ricemath-xprecfft-<version>.tar.gz.
    %
    %   tarball = build_pkg(out_dir, mex_file)
    %
    % Inputs:
    %   out_dir  - folder for the staging folder and the tarball (text); made if missing.
    %   mex_file - path of the built MEX file ricemath_xprecfft_mex (text).
    % Outputs:
    %   tarball - full path of the written tarball (text).
    % Errors:
    %   build_pkg:missing_file when the MEX file or a source file does not exist.
    %   The function writes only below out_dir. It never writes into the source tree.
    %
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    matlab_dir = fileparts(here);
    root = fileparts(matlab_dir);
    if ~exist(mex_file, 'file')
        error('build_pkg:missing_file', 'build_pkg: MEX file not found: %s', mex_file);
    end
    version = read_version(fullfile(here, 'DESCRIPTION'));
    name = ['ricemath-xprecfft-' version];
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    stage = fullfile(out_dir, name);
    inst = fullfile(stage, 'inst');
    mkdir(inst);
    copy_tree(fullfile(matlab_dir, 'src', '*.m'), inst);
    mkdir(fullfile(inst, '+ricemath'));
    copyfile(fullfile(matlab_dir, 'generated', '+ricemath', '*'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, inst);
    copyfile(fullfile(here, 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    write_index(fullfile(stage, 'INDEX'), mex_file);
    tar_file = fullfile(out_dir, [name '.tar']);
    tar(tar_file, name, out_dir);
    gzip(tar_file, out_dir);
    delete(tar_file);
    tarball = fullfile(out_dir, [name '.tar.gz']);
end

function version = read_version(file)
    text = fileread(file);
    found = regexp(text, '^Version:\s*(\S+)', 'tokens', 'once', 'lineanchors');
    if isempty(found)
        error('build_pkg:missing_file', 'build_pkg: no Version line in %s', file);
    end
    version = found{1};
end

function copy_tree(pattern, target)
    files = dir(pattern);
    for k = 1:numel(files)
        copyfile(fullfile(files(k).folder, files(k).name), target);
    end
end

function write_index(file, mex_file)
    old = path();
    restore = onCleanup(@() path(old));
    addpath(fileparts(mex_file));
    names = ricemath_xprecfft_call('functions');
    fid = fopen(file, 'w');
    fprintf(fid, 'ricemath-xprecfft >> ricemath xprecfft\n');
    fprintf(fid, 'Double-double functions\n');
    for k = 1:numel(names)
        fprintf(fid, '  ricemath.xprecfft.%s\n', names{k});
    end
    fclose(fid);
end
