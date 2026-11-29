import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;

import org.yamcs.YConfiguration;
import org.yamcs.mdb.ContainerProcessingResult;
import org.yamcs.mdb.Mdb;
import org.yamcs.mdb.MdbFactory;
import org.yamcs.mdb.XtceTmExtractor;
import org.yamcs.parameter.ParameterValue;
import org.yamcs.parameter.ParameterValueList;
import org.yamcs.utils.TimeEncoding;
import org.yamcs.xtce.Parameter;
import org.yamcs.xtce.SequenceContainer;

/**
 * Decodes test vectors with each Orders container using Yamcs, for
 * tests/interop: the values tcs-xtce gives with --resolve-open's Yamcs
 * resolutions must be the same.  Run with Yamcs's jars, for example those
 * of a release's lib directory:
 *
 *   java -cp 'yamcs-5.14.1/lib/*' YamcsHarness.java orders.xtce \
 *       orders.vectors orders.yamcs cache
 */
public class YamcsHarness {
	/**
	 * Loads the XTCE file, decodes every vector with every container and
	 * writes one line per decode.
	 *
	 * @param args xtce-file vectors-file output-file cache-dir
	 */
	public static void main(String[] args) throws Exception {
		Path xtce = Path.of(args[0]).toAbsolutePath();
		List<String> vecs = Files.readAllLines(Path.of(args[1]));
		Path out = Path.of(args[2]);
		TimeEncoding.setUp();
		MdbFactory.setupTool(Path.of(args[3]).toAbsolutePath());
		YConfiguration cfg = YConfiguration.wrap(Map.of("type", "xtce",
		                "args", Map.of("file", xtce.toString())));
		Mdb mdb = MdbFactory.createInstance(List.of(cfg), false, false);
		String[] names = { "BeMsb", "BeLsb", "LeMsb", "LeLsb" };
		List<String> lines = new ArrayList<>();
		for (String c : names) {
			SequenceContainer sc =
			        mdb.getSequenceContainer("/Orders/" + c);
			for (String v : vecs) {
				v = v.trim();
				if (v.isEmpty())
					continue;
				lines.add(c + " " + v + ": " + decode(mdb, sc, c, v));
			}
		}
		Files.write(out, lines);

	}

	/**
	 * Reads the package-private exception field of a result.
	 *
	 * @param r the processing result
	 * @return the exception Yamcs recorded, or null
	 */
	static Throwable failure(ContainerProcessingResult r)
	                throws ReflectiveOperationException {
		var f = ContainerProcessingResult.class
		        .getDeclaredField("exception");
		f.setAccessible(true);
		return (Throwable) f.get(r);
	}

	/**
	 * Decodes one vector with one container.
	 *
	 * @param mdb the loaded MDB
	 * @param sc  the root container, or null if Yamcs has none
	 * @param c   the container name
	 * @param hex the packet as hex
	 * @return the eight raw values in hex, or "error <message>"
	 */
	static String decode(Mdb mdb, SequenceContainer sc, String c,
	                     String hex) {
		if (sc == null)
			return "error no container /Orders/" + c;
		try {
			XtceTmExtractor ex = new XtceTmExtractor(mdb);
			ex.provideAll();
			byte[] b = HexFormat.of().parseHex(hex);
			ContainerProcessingResult r = ex.processPacket(b, 0, 0,
			                0, sc);
			Throwable t = failure(r);
			if (t != null)
				return "error " + t.getMessage();
			ParameterValueList pvl = r.getParameterResult();
			StringBuilder sb = new StringBuilder();
			for (int i = 0;; i++) {
				String pn = "/Orders/" + c + "F" + i;
				Parameter p = mdb.getParameter(pn);
				if (p == null)
					break;
				ParameterValue pv = pvl.getFirstInserted(p);
				if (pv == null)
					return "error no value for " + pn;
				long raw = Integer.toUnsignedLong(
				                pv.getRawValue().getUint32Value());
				if (i > 0)
					sb.append(' ');
				sb.append(Long.toHexString(raw));
			}
			return sb.toString();
		} catch (Exception e) {
			return "error " + e;
		}
	}
}
