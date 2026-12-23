function test_pkg()
    % TEST_PKG  Tests of the Octave package build and install (run by run_tests).
    %
    %   run_tests()
    %
    % Copyright (c) 2026 Kevin J. Rice
    error('test_pkg holds only %! test blocks; run it with run_tests');
end

%!function remove_all(work, old_path, old_prefix, old_arch, old_list)
%!  pkg('local_list', old_list);
%!  pkg('prefix', old_prefix, old_arch);
%!  path(old_path);
%!  if exist(work, 'dir')
%!    confirm_recursive_rmdir(false, 'local');
%!    rmdir(work, 's');
%!  end
%!endfunction

%!test
%! tests = fileparts(which('run_tests'));
%! mex = which('ricemath_xprecfft_mex');
%! assert(!isempty(mex), 'the MEX file is not on the path');
%! old_path = path();
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! work = tempname();
%! mkdir(work);
%! cleanup = onCleanup(@() remove_all(work, old_path, old_prefix, old_arch, old_list));
%! addpath(fullfile(tests, '..', 'pkg'));
%! before = dir(fullfile(tests, '..', '..', '*'));
%! tarball = build_pkg(fullfile(work, 'out'), mex);
%! assert(exist(tarball, 'file') == 2);
%! assert(!isempty(strfind(tarball, 'ricemath-xprecfft-')));
%! pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
%! mkdir(fullfile(work, 'prefix'));
%! mkdir(fullfile(work, 'arch'));
%! pkg('local_list', fullfile(work, 'octave_packages'));
%! evalc('pkg(''install'', ''-local'', tarball)');
%! pkg('load', 'ricemath-xprecfft');
%! assert(ricemath.xprecfft.version(), '0.0.0');
%! out = ricemath.xprecfft.add(ricemath.xprecfft.from(1), ricemath.xprecfft.from(2));
%! assert(out.hi, 3);
%! evalc('pkg(''uninstall'', ''ricemath-xprecfft'')');
%! after = dir(fullfile(tests, '..', '..', '*'));
%! assert({after.name}, {before.name});

%!test
%! tests = fileparts(which('run_tests'));
%! addpath(fullfile(tests, '..', 'pkg'));
%! try
%!   build_pkg(tempname(), '/nonexistent/ricemath_xprecfft_mex.mex');
%!   error('no error raised');
%! catch caught
%!   assert(caught.identifier, 'build_pkg:missing_file');
%! end
